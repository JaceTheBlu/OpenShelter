//! Production cycles of the rooms (GAME_RULES § 4.1).
//!
//! A production room with residents advances its cycle by one step; at the end of the
//! cycle it becomes `Ready` and waits for the collection (`commands/collect.rs`). A radio
//! (§ 9.5) has the same cycle; ready, it waits for `systems/recruitment.rs`.

use crate::commands::collect;
use crate::constants::MIN_CYCLE;
use crate::data::Registry;
use crate::data::defs::AptitudeBounds;
use crate::data::defs::PetBonus;
#[cfg(test)]
use crate::data::defs::ProductionDef;
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::{Resident, Room, RoomState};
use crate::state::GameState;
use crate::systems::pets;
use crate::systems::steady::{CrewSums, RoomFacts};
use crate::systems::{TickContext, progression};
use crate::units::{Bp, Ms};

/// Percentage base of the cycle formula (`× 100 / (100 + …)`, GAME_RULES § 4.1).
const CYCLE_PERCENT: u64 = 100;

/// Advances the cycle of every production room and radio by one step.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    // Offline the residents are read once per room for the cycle and the bonus chance
    // (docs/PERFORMANCE.md § 4.2, measured by `bench_offline`).
    let fortune = if ctx.offline {
        registry.rules().fortune_aptitude.as_ref()
    } else {
        None
    };
    // Offline the rooms and what the content says of them are kept (taken out of the
    // context while the collections change it).
    let mut steady = ctx.steady.take();
    if let Some(steady) = steady.as_deref_mut() {
        let cycling = steady.rooms.iter_mut().filter(|r| r.facts.cycle.is_some());
        for kept in cycling {
            let known = Known {
                crew: &mut kept.crew,
                blocked: kept.blocked,
            };
            advance(ctx, kept.id, &kept.facts, Some(known), fortune);
        }
    } else {
        let rooms: Vec<RoomId> = ctx.state.rooms.keys().copied().collect();
        for room in rooms {
            let Some(instance) = ctx.state.rooms.get(&room) else {
                continue;
            };
            let facts = RoomFacts::of(registry, instance);
            advance(ctx, room, &facts, None, fortune);
        }
    }
    ctx.steady = steady;
}

/// What the offline progression knows of a room beyond what its content says.
struct Known<'a> {
    /// Where its crew is kept.
    crew: &'a mut Option<CrewSums>,
    /// True if an incident pauses it.
    blocked: bool,
}

/// Advances the cycle of `room`, described by `facts`, by one step. `kept`: what is known
/// of it offline.
fn advance(
    ctx: &mut TickContext<'_>,
    room: RoomId,
    facts: &RoomFacts,
    kept: Option<Known<'_>>,
    fortune: Option<&ContentId>,
) {
    let Some((cycle, crew)) = running_cycle(ctx.state, ctx.registry, room, facts, kept, fortune)
    else {
        return;
    };
    let Some(instance) = ctx.state.rooms.get_mut(&room) else {
        return;
    };
    let elapsed = match instance.state {
        RoomState::Idle => Ms::ZERO,
        RoomState::Producing {
            elapsed,
            cycle: old,
        } => rescale(elapsed, old, cycle),
        // Offline, a ready room is collected right away (GAME_RULES § 8); a ready
        // radio waits for its recruitment.
        RoomState::Ready if ctx.offline && facts.output.is_some() => cycle,
        RoomState::Ready => return,
    } + ctx.step;
    if let (true, Some(output)) = (ctx.offline, &facts.output) {
        // Offline (GAME_RULES § 8): every cycle completed by `elapsed` is collected
        // (several in one coarse step if the cycle is short), the time beyond a
        // completed cycle counting for the next one.
        let (times, elapsed) = completed_cycles(elapsed, cycle);
        instance.state = RoomState::Producing { elapsed, cycle };
        if times > 0 {
            let output = collect::Output::from_facts(output);
            collect_offline(ctx, room, &output, times, &crew);
        }
    } else if elapsed >= cycle {
        instance.state = RoomState::Ready;
        ctx.events.push(SimEvent::RoomReady { room });
    } else {
        instance.state = RoomState::Producing { elapsed, cycle };
    }
}

/// Number of cycles of `cycle` completed by `elapsed`, and the progress of the next one.
fn completed_cycles(elapsed: Ms, cycle: Ms) -> (u32, Ms) {
    // `cycle` is at least MIN_CYCLE, never 0.
    let completed = elapsed
        .as_millis()
        .checked_div(cycle.as_millis())
        .unwrap_or(0);
    let rest = elapsed
        .as_millis()
        .checked_rem(cycle.as_millis())
        .unwrap_or(0);
    (
        u32::try_from(completed).unwrap_or(u32::MAX),
        Ms::from_millis(rest),
    )
}

/// Offline: `times` collections of `room` in a row (the residents do not change during the
/// step). Their experience is kept in `TickContext::offline_xp` if the caller gives one
/// (given at the end of the offline progression), else given at once.
fn collect_offline(
    ctx: &mut TickContext<'_>,
    room: RoomId,
    output: &collect::Output<'_>,
    times: u32,
    crew: &Crew,
) {
    let chance = collect::chance_of(crew.fortune, crew.present);
    collect::take_output(ctx, room, output, times, chance);
    let xp = ctx.registry.rules().xp_per_collect.saturating_mul(times);
    match ctx.offline_xp.as_deref_mut() {
        Some(pending) => {
            let total = pending.entry(room).or_insert(0);
            *total = total.saturating_add(xp);
        }
        None => progression::grant_room_xp(ctx.state, ctx.registry, ctx.events, room, xp),
    }
}

/// The cycle of `room`, described by `facts`, and its crew, if it advances during this
/// step: a production room or radio, enabled (GAME_RULES § 2.4), with at least one resident
/// and no incident that blocks the production (§ 6.2). `None` otherwise (the cycle is
/// paused). The crew is the one `kept`, else it is read from the residents (their fortunes
/// added up if `fortune` is the fortune aptitude) and kept.
fn running_cycle(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    facts: &RoomFacts,
    kept: Option<Known<'_>>,
    fortune: Option<&ContentId>,
) -> Option<(Ms, Crew)> {
    let cycle = facts.cycle?;
    let instance = state.room(room)?;
    let paused = match &kept {
        Some(known) => instance.residents().is_empty() || !instance.is_powered() || known.blocked,
        None => pause(state, registry, instance).is_some(),
    };
    if paused {
        return None;
    }
    let read = || {
        let residents = instance.residents().iter().copied();
        let bounds = registry.aptitude_bounds();
        Crew::of(state, residents, facts.aptitude.as_ref(), fortune, bounds)
    };
    let crew = match kept.map(|known| known.crew) {
        Some(&mut Some(sums)) => Crew::from(sums),
        Some(kept) => {
            let crew = read();
            *kept = Some(CrewSums::from(&crew));
            crew
        }
        None => read(),
    };
    let duration = weighted_duration(
        cycle.base,
        crew.aptitude,
        cycle.aptitude_weight,
        crew.average_morale(),
    );
    // Only the cycles of production (§ 12.1 refers to § 4.1), not the radio.
    let duration = match &facts.output {
        Some(_) => with_pets(duration, crew.pets, crew.present),
        None => duration,
    };
    Some((duration, crew))
}

impl From<CrewSums> for Crew {
    fn from(sums: CrewSums) -> Self {
        Self {
            aptitude: sums.aptitude,
            morale: sums.morale,
            fortune: sums.fortune,
            present: sums.present,
            pets: sums.pets,
        }
    }
}

impl From<&Crew> for CrewSums {
    fn from(crew: &Crew) -> Self {
        Self {
            aptitude: crew.aptitude,
            morale: crew.morale,
            fortune: crew.fortune,
            present: crew.present,
            pets: crew.pets,
        }
    }
}

/// Why the cycle of a room does not advance (GAME_RULES § 2.4, § 4.1 and § 6.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pause {
    /// No resident in the room.
    NoResident,
    /// Disabled by a power shortage.
    Unpowered,
    /// An incident that blocks the production is in progress.
    Incident,
}

/// Why the cycle of `room` is paused, checked in this order: no resident, disabled, incident
/// that blocks the production. `None` if nothing pauses it.
pub(crate) fn pause(state: &GameState, registry: &Registry, room: &Room) -> Option<Pause> {
    if room.residents().is_empty() {
        Some(Pause::NoResident)
    } else if !room.is_powered() {
        Some(Pause::Unpowered)
    } else if is_blocked_by_incident(state, registry, room.id()) {
        Some(Pause::Incident)
    } else {
        None
    }
}

/// True if an incident in progress in `room` pauses its production (`blocks_production`,
/// GAME_RULES § 6.2).
pub(crate) fn is_blocked_by_incident(state: &GameState, registry: &Registry, room: RoomId) -> bool {
    state
        .incident(room)
        .and_then(|incident| registry.incident(incident.def()))
        .is_some_and(|def| def.blocks_production)
}

/// Duration of a cycle of `room` with its current residents (GAME_RULES § 4.1);
/// `None` for a room without a cycle.
pub(crate) fn current_cycle(state: &GameState, registry: &Registry, room: &Room) -> Option<Ms> {
    cycle_with(state, registry, room, room.residents().iter().copied())
}

/// Duration of a cycle of `room` if `residents` worked in it (GAME_RULES § 4.1); `None`
/// for a room without a cycle. Unknown residents are ignored.
pub(crate) fn cycle_with(
    state: &GameState,
    registry: &Registry,
    room: &Room,
    residents: impl Iterator<Item = ResidentId>,
) -> Option<Ms> {
    let facts = RoomFacts::of(registry, room);
    let cycle = facts.cycle?;
    let bounds = registry.aptitude_bounds();
    let crew = Crew::of(state, residents, facts.aptitude.as_ref(), None, bounds);
    let duration = weighted_duration(
        cycle.base,
        crew.aptitude,
        cycle.aptitude_weight,
        crew.average_morale(),
    );
    Some(match &facts.output {
        Some(_) => with_pets(duration, crew.pets, crew.present),
        None => duration,
    })
}

/// A duration shortened by the mean pet of the `present` residents (§ 12.1), at least
/// [`MIN_CYCLE`].
fn with_pets(duration: Ms, sum: u64, present: u64) -> Ms {
    pets::shortened(duration, pets::mean(sum, present)).max(MIN_CYCLE)
}

/// Duration of a work of `base` done by the residents of `room`, with `aptitude_weight`
/// for the main aptitude of its type: the formula of a production cycle, for the crafts
/// (GAME_RULES § 10.5). `None` for an unknown room type.
pub(crate) fn crew_duration(
    state: &GameState,
    registry: &Registry,
    room: &Room,
    base: Ms,
    aptitude_weight: u32,
) -> Option<Ms> {
    let def = registry.room(room.def())?;
    let bounds = registry.aptitude_bounds();
    let residents = room.residents().iter().copied();
    let crew = Crew::of(state, residents, def.aptitude.as_ref(), None, bounds);
    let duration = weighted_duration(base, crew.aptitude, aptitude_weight, crew.average_morale());
    let speed: u64 = room
        .residents()
        .iter()
        .map(|&id| u64::from(pets::value_of(state, id, PetBonus::CraftingSpeed)))
        .sum();
    Some(with_pets(duration, speed, crew.present))
}

/// The residents present in a room: sums read in one pass.
#[derive(Debug, Default)]
struct Crew {
    /// Effective main aptitudes.
    aptitude: u64,
    /// Morale factors, in basis points.
    morale: u64,
    /// Effective fortunes (0 unless asked for).
    fortune: u64,
    /// Residents present.
    present: u64,
    /// `production_speed` values of the pets, in basis points.
    pets: u64,
}

impl Crew {
    /// The `residents` (unknown ones are ignored): their effective `main` aptitude, and their
    /// fortune if `fortune` is the fortune aptitude.
    fn of(
        state: &GameState,
        residents: impl Iterator<Item = ResidentId>,
        main: Option<&ContentId>,
        fortune: Option<&ContentId>,
        bounds: Option<&AptitudeBounds>,
    ) -> Self {
        let mut crew = Self::default();
        for resident in residents.filter_map(|id| state.resident(id)) {
            crew.add(resident, main, fortune, bounds);
        }
        crew
    }

    /// Average morale factor of the residents present.
    fn average_morale(&self) -> Bp {
        let morale = self.morale.checked_div(self.present).unwrap_or(0);
        Bp::from_bp(u32::try_from(morale).unwrap_or(u32::MAX))
    }

    fn add(
        &mut self,
        resident: &Resident,
        main: Option<&ContentId>,
        fortune: Option<&ContentId>,
        bounds: Option<&AptitudeBounds>,
    ) {
        if let Some(bounds) = bounds {
            if let Some(aptitude) = main {
                let value = resident.effective_aptitude(aptitude, bounds);
                self.aptitude = self.aptitude.saturating_add(u64::from(value));
            }
            if let Some(fortune) = fortune {
                let value = resident.effective_aptitude(fortune, bounds);
                self.fortune = self.fortune.saturating_add(u64::from(value));
            }
        }
        let factor = u64::from(resident.morale_factor().as_bp());
        self.morale = self.morale.saturating_add(factor);
        self.present = self.present.saturating_add(1);
        let pet = pets::value(resident, PetBonus::ProductionSpeed);
        self.pets = self.pets.saturating_add(u64::from(pet));
    }
}

/// `cycle_ms = base_cycle_ms × 100 / (100 + aptitude_sum × aptitude_weight × morale)`
/// (GAME_RULES § 4.1), in integers (§ 0): the product is computed left to right and
/// divided by 10 000 after the multiplication by the morale factor (rounded down); the
/// cycle is rounded up to the millisecond, at least [`MIN_CYCLE`].
#[cfg(test)]
pub(crate) fn cycle_duration(
    base: Ms,
    aptitude_sum: u64,
    production: &ProductionDef,
    morale: Bp,
) -> Ms {
    weighted_duration(base, aptitude_sum, production.aptitude_weight, morale)
}

/// [`cycle_duration`] for any weight of the aptitude (production or recruitment).
fn weighted_duration(base: Ms, aptitude_sum: u64, aptitude_weight: u32, morale: Bp) -> Ms {
    let weighted = aptitude_sum.saturating_mul(u64::from(aptitude_weight));
    let bonus = weighted.saturating_mul(u64::from(morale.as_bp())) / u64::from(Bp::ONE.as_bp());
    let divisor = CYCLE_PERCENT.saturating_add(bonus);
    let cycle = base
        .as_millis()
        .saturating_mul(CYCLE_PERCENT)
        .div_ceil(divisor);
    Ms::from_millis(cycle).max(MIN_CYCLE)
}

/// Progress `elapsed` of a cycle of `old` milliseconds, kept in proportion for a cycle of
/// `new` milliseconds (rounded down, GAME_RULES § 4.1).
pub(crate) fn rescale(elapsed: Ms, old: Ms, new: Ms) -> Ms {
    if old == new {
        return elapsed;
    }
    if let Some(scaled) = elapsed.as_millis().checked_mul(new.as_millis()) {
        return Ms::from_millis(scaled.checked_div(old.as_millis()).unwrap_or(0));
    }
    let scaled = u128::from(elapsed.as_millis()) * u128::from(new.as_millis());
    let scaled = scaled.checked_div(u128::from(old.as_millis())).unwrap_or(0);
    Ms::from_millis(u64::try_from(scaled).unwrap_or(u64::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::ContentId;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id};

    /// New game with a generator (room 9, level 1, base cycle 30 s) on columns 4 to 6, and
    /// residents 3 and 4 in it with a vigor of 3 and 5, at morale 50.
    fn sim_with_workers() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        let def = id("test:generator");
        sim.apply(Command::BuildRoom {
            def,
            floor: 0,
            column: 4,
        })
        .unwrap();
        for (resident, vigor) in [(3, 3), (4, 5)] {
            set_vigor(&mut sim, resident, vigor);
            sim.apply(Command::AssignResident {
                resident: ResidentId(resident),
                room: Some(RoomId(9)),
            })
            .unwrap();
        }
        sim.drain_events();
        sim
    }

    fn set_vigor(sim: &mut Simulation, resident: u32, vigor: u32) {
        let resident = sim
            .state_mut()
            .residents
            .get_mut(&ResidentId(resident))
            .unwrap();
        resident.aptitudes.insert(id("test:vigor"), vigor);
        resident.morale = 50;
    }

    fn generator_production(sim: &Simulation) -> ProductionDef {
        let def: ContentId = id("test:generator");
        sim.registry()
            .room(&def)
            .unwrap()
            .production
            .clone()
            .unwrap()
    }

    fn state_of(sim: &Simulation, room: u32) -> RoomState {
        sim.state().room(RoomId(room)).unwrap().state()
    }

    #[test]
    fn cycle_duration_follows_the_formula() {
        let sim = fixture_sim("test_minimal");
        let production = generator_production(&sim); // aptitude_weight 10
        let base = Ms::from_seconds(30);
        let morale = Bp::from_bp(7_500);
        // Aptitude 8: 8 × 10 × 7 500 / 10 000 = 60; 30 000 × 100 / 160 = 18 750 exactly.
        let cycle = cycle_duration(base, 8, &production, morale);
        assert_eq!(cycle, Ms::from_millis(18_750));
        // Aptitude 1: 1 × 10 × 7 500 / 10 000 = 7.5, rounded down to 7;
        // 3 000 000 / 107 = 28 037.38, rounded up to 28 038.
        let cycle = cycle_duration(base, 1, &production, morale);
        assert_eq!(cycle, Ms::from_millis(28_038));
        // No aptitude: 30 000 × 100 / 100 = 30 000.
        assert_eq!(cycle_duration(base, 0, &production, morale), base);
        // Huge aptitude: 3 000 000 / (100 + 750 000) = 3.99…, rounded up to 4, then the
        // minimum of 1 000 ms.
        let cycle = cycle_duration(base, 100_000, &production, morale);
        assert_eq!(cycle, Ms::from_millis(1_000));
    }

    #[test]
    fn current_cycle_sums_aptitudes_and_averages_morale_factors() {
        let mut sim = sim_with_workers();
        // Vigor 3 + 5 = 8, factors 7 500 and 7 500: 18 750 ms (see above).
        let room = sim.state().room(RoomId(9)).unwrap();
        let cycle = current_cycle(sim.state(), sim.registry(), room);
        assert_eq!(cycle, Some(Ms::from_millis(18_750)));
        // Morale 0 and 100: factors 5 000 and 10 000, average 7 500: same cycle.
        let residents = &mut sim.state_mut().residents;
        residents.get_mut(&ResidentId(3)).unwrap().morale = 0;
        residents.get_mut(&ResidentId(4)).unwrap().morale = 100;
        let room = sim.state().room(RoomId(9)).unwrap();
        let cycle = current_cycle(sim.state(), sim.registry(), room);
        assert_eq!(cycle, Some(Ms::from_millis(18_750)));
        // Morale 0 and 1: factors 5 000 and 5 050, average 5 025;
        // 8 × 10 × 5 025 / 10 000 = 40.2 → 40; 3 000 000 / 140 = 21 428.57 → 21 429.
        let residents = &mut sim.state_mut().residents;
        residents.get_mut(&ResidentId(4)).unwrap().morale = 1;
        let room = sim.state().room(RoomId(9)).unwrap();
        let cycle = current_cycle(sim.state(), sim.registry(), room);
        assert_eq!(cycle, Some(Ms::from_millis(21_429)));
        // The entrance has no production.
        let entrance = sim.state().room(RoomId(1)).unwrap();
        assert_eq!(current_cycle(sim.state(), sim.registry(), entrance), None);
    }

    #[test]
    fn room_becomes_ready_at_the_end_of_its_cycle() {
        let mut sim = sim_with_workers();
        // Cycle 18 750 ms: 187 steps make 18 700 ms, the 188th ends the cycle.
        sim.advance(Ms::from_millis(18_700));
        assert_eq!(
            state_of(&sim, 9),
            RoomState::Producing {
                elapsed: Ms::from_millis(18_700),
                cycle: Ms::from_millis(18_750)
            }
        );
        assert_eq!(sim.drain_events(), []);
        sim.advance(Ms::from_millis(100));
        assert_eq!(state_of(&sim, 9), RoomState::Ready);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomReady { room: RoomId(9) }]
        );
        // A ready room waits for the collection.
        sim.advance(Ms::from_seconds(60));
        assert_eq!(state_of(&sim, 9), RoomState::Ready);
        assert_eq!(sim.drain_events(), []);
    }

    #[test]
    fn room_without_resident_does_not_produce() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.advance(Ms::from_seconds(120));
        assert_eq!(state_of(&sim, 9), RoomState::Idle);
        // The entrance, without production, stays idle with residents too.
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(1)),
        })
        .unwrap();
        sim.advance(Ms::from_seconds(120));
        assert_eq!(state_of(&sim, 1), RoomState::Idle);
    }

    #[test]
    fn progress_is_kept_in_proportion_when_the_residents_change() {
        let mut sim = sim_with_workers();
        // 6 000 ms of a cycle of 18 750 ms.
        sim.advance(Ms::from_seconds(6));
        // Resident 4 leaves: vigor 3, 3 × 10 × 7 500 / 10 000 = 22.5 → 22;
        // cycle 3 000 000 / 122 = 24 590.16 → 24 591.
        sim.apply(Command::AssignResident {
            resident: ResidentId(4),
            room: None,
        })
        .unwrap();
        sim.advance(Ms::from_millis(100));
        // 6 000 × 24 591 / 18 750 = 7 869.12 → 7 869, plus the step of 100 ms.
        assert_eq!(
            state_of(&sim, 9),
            RoomState::Producing {
                elapsed: Ms::from_millis(7_969),
                cycle: Ms::from_millis(24_591)
            }
        );
        // Everyone leaves: the cycle is paused, its progress kept.
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: None,
        })
        .unwrap();
        sim.advance(Ms::from_seconds(60));
        assert_eq!(
            state_of(&sim, 9),
            RoomState::Producing {
                elapsed: Ms::from_millis(7_969),
                cycle: Ms::from_millis(24_591)
            }
        );
    }

    #[test]
    fn rescale_keeps_the_proportion_rounded_down() {
        let (old, new) = (Ms::from_millis(3), Ms::from_millis(2));
        // 1 × 2 / 3 = 0.67 → 0; 2 × 2 / 3 = 1.33 → 1.
        assert_eq!(rescale(Ms::from_millis(1), old, new), Ms::ZERO);
        assert_eq!(rescale(Ms::from_millis(2), old, new), Ms::from_millis(1));
        assert_eq!(rescale(Ms::from_millis(2), old, old), Ms::from_millis(2));
        assert_eq!(rescale(Ms::from_millis(2), Ms::ZERO, new), Ms::ZERO);
    }
}
