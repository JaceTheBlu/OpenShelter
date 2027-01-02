//! Morale of the residents (GAME_RULES § 3.4).
//!
//! Once per minute of game time ([`MORALE_PERIOD`]), the morale of each resident moves by
//! one point toward its target. The morale factor used by the production is
//! `Resident::morale_factor`.

use crate::constants::MORALE_PERIOD;
use crate::data::Registry;
use crate::data::defs::{AptitudeBounds, RoomDef, RoomRecruitmentDef};
use crate::ids::ContentId;
use crate::model::effective_value;
use crate::model::{Resident, Room};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::systems::steady::{CrewSums, Member, Settled, Steady};
use crate::units::Ms;

/// Target without any bonus or malus.
const TARGET_BASE: i32 = 50;
/// Bonus when the main aptitude of the room is the best aptitude of the resident.
const BEST_APTITUDE_BONUS: i32 = 20;
/// Bonus when the resident is assigned to a room.
const ASSIGNED_BONUS: i32 = 10;
/// Malus during a food or water shortage.
const SHORTAGE_MALUS: i32 = 20;
/// Malus while an incident is in progress in the shelter.
const INCIDENT_MALUS: i32 = 10;
/// Bonus while the resident is in a couple.
const COUPLE_BONUS: i32 = 10;
/// Highest morale.
const MAX_MORALE: i32 = 100;

/// Moves the morale of each resident one point toward its target, once per minute.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if !ctx
        .state
        .time
        .as_millis()
        .is_multiple_of(MORALE_PERIOD.as_millis())
    {
        return;
    }
    // Offline the rooms are read once for the whole absence; else at this step.
    let mut own;
    let steady = if let Some(steady) = ctx.steady.as_deref_mut() {
        steady
    } else {
        own = Steady::new(ctx.state, ctx.registry);
        &mut own
    };
    step(ctx.state, ctx.registry, ctx.offline, steady);
}

/// The morale step, with the rooms of `steady`. Offline it also adds up the morale factors
/// of each room, for the next production steps, and keeps what it reads from the
/// aptitudes.
fn step(state: &mut GameState, registry: &Registry, offline: bool, steady: &mut Steady) {
    let malus = shelter_malus(state, registry);
    let now = state.time;
    let aptitudes = Aptitudes::of(registry);
    let fortune = registry.rules().fortune_aptitude.as_ref();
    // Only the radios are looked up.
    let radio = steady
        .rooms
        .iter()
        .filter(|kept| kept.facts.radio)
        .filter_map(|kept| state.room(kept.id))
        .map(|room| radio_share(state, room, registry.room(room.def())))
        .fold(0, u32::saturating_add);
    let radio = capped_radio_bonus(registry, radio);
    // Everybody was at its target and nothing it reads changed: nobody moves, and the
    // sums of the morale factors stand.
    let settled = offline
        && steady
            .settled
            .is_some_and(|s| s.malus == malus && s.radio == radio && now < s.until);
    if settled {
        return;
    }
    // Nothing kept yet, or forgotten after a change: read again.
    let fresh = steady.members.len() != state.residents.len();
    if fresh {
        steady.members.clear();
    }
    for room in &mut steady.rooms {
        match &mut room.crew {
            _ if fresh => room.crew = offline.then(CrewSums::default),
            Some(sums) => sums.morale = 0,
            None => {}
        }
    }
    let mut still = true;
    let mut until = Ms::from_millis(u64::MAX);
    // The target of a resident reads nothing of the others: computed and applied in one
    // pass (docs/PERFORMANCE.md § 9, `bench_offline`).
    for (position, resident) in state.residents.values_mut().enumerate() {
        let member = match steady.members.get(position) {
            Some(&member) if !member.stale => member,
            _ => {
                let member = read_member(resident, steady, &aptitudes);
                match steady.members.get_mut(position) {
                    Some(kept) => *kept = member,
                    None => steady.members.push(member),
                }
                member
            }
        };
        // Outside, the morale is frozen (§ 11.0).
        if resident.away.is_some() {
            continue;
        }
        let target = target_with(member.room.is_some(), member.best, malus);
        let target = with_bonuses(target, resident, now, radio);
        still &= resident.morale == target;
        resident.morale = match resident.morale.cmp(&target) {
            std::cmp::Ordering::Less => resident.morale.saturating_add(1),
            std::cmp::Ordering::Greater => resident.morale.saturating_sub(1),
            std::cmp::Ordering::Equal => target,
        };
        if !offline {
            continue;
        }
        if let Some(bond) = resident.bond().filter(|bond| now < bond.until) {
            until = until.min(bond.until);
        }
        let Some(kept) = member.room.and_then(|index| steady.rooms.get_mut(index)) else {
            continue;
        };
        let Some(sums) = &mut kept.crew else {
            continue;
        };
        sums.add_morale(resident);
        if fresh {
            let main = kept.facts.aptitude.as_ref();
            sums.add(resident, main, fortune, aptitudes.bounds);
        }
    }
    steady.settled = (offline && still).then_some(Settled {
        malus,
        radio,
        until,
    });
}

/// What the morale keeps of `resident`: its room, and whether the main aptitude of that
/// room is its best one.
fn read_member(resident: &Resident, steady: &Steady, aptitudes: &Aptitudes<'_>) -> Member {
    let room = resident.room().and_then(|id| steady.index(id));
    let aptitude = room
        .and_then(|index| steady.rooms.get(index))
        .and_then(|room| room.facts.aptitude.as_ref());
    Member {
        id: resident.id(),
        stale: false,
        room,
        best: aptitude.is_some_and(|aptitude| aptitudes.is_best(resident, aptitude)),
    }
}

/// Main aptitude of the room type `def`, if it has one.
#[cfg(test)]
fn main_aptitude<'a>(registry: &'a Registry, def: &ContentId) -> Option<&'a ContentId> {
    registry.room(def).and_then(|def| def.aptitude.as_ref())
}

/// Target morale of `resident` (GAME_RULES § 3.4), 0 to 100: 50, + 20 if it works in a room
/// whose main aptitude is its best aptitude (ties included), + 10 if it is assigned to a
/// room, − 20 during a food or water shortage, − 10 while an incident is in progress in the
/// shelter, + 10 while in a couple, + the bonus of the radios ([`radio_bonus`]).
// The step computes the shelter malus once for every resident (`target_with`).
#[cfg(test)]
pub(crate) fn target(state: &GameState, registry: &Registry, resident: &Resident) -> u8 {
    let room = resident.room().and_then(|id| state.room(id));
    let aptitude = room.and_then(|room| main_aptitude(registry, room.def()));
    let aptitudes = Aptitudes::of(registry);
    let malus = shelter_malus(state, registry);
    let best = aptitude.is_some_and(|aptitude| aptitudes.is_best(resident, aptitude));
    let target = target_with(room.is_some(), best, malus);
    with_bonuses(target, resident, state.time, radio_bonus(state, registry))
}

/// `target` plus the bonus of a couple whose bond has not ended at `now` and the bonus
/// `radio` of the radios.
fn with_bonuses(target: u8, resident: &Resident, now: Ms, radio: i32) -> u8 {
    let bonded = resident.bond().is_some_and(|bond| now < bond.until);
    let couple = if bonded { COUPLE_BONUS } else { 0 };
    let target = i32::from(target)
        .saturating_add(couple)
        .saturating_add(radio);
    u8::try_from(target.min(MAX_MORALE)).unwrap_or(0)
}

/// Bonus of the radios, the same for every resident (GAME_RULES § 9.5): the sum of their
/// [`radio_share`], capped ([`capped_radio_bonus`]).
// The step adds up the shares while it reads the rooms.
#[cfg(test)]
fn radio_bonus(state: &GameState, registry: &Registry) -> i32 {
    let sum = state
        .rooms()
        .map(|room| radio_share(state, room, registry.room(room.def())))
        .fold(0, u32::saturating_add);
    capped_radio_bonus(registry, sum)
}

/// `morale_bonus(level) × modules` of `room`, of type `def`, if it is a powered radio
/// without incident that has at least one resident; else 0.
fn radio_share(state: &GameState, room: &Room, def: Option<&RoomDef>) -> u32 {
    let Some(recruitment) = def.and_then(|def| def.recruitment.as_ref()) else {
        return 0;
    };
    if !room.is_powered() || room.residents().is_empty() || state.has_incident(room.id()) {
        return 0;
    }
    room_morale_bonus(recruitment, room)
}

/// `morale_bonus(level) × modules` of a radio at work.
pub(crate) fn room_morale_bonus(recruitment: &RoomRecruitmentDef, room: &Room) -> u32 {
    let bonus = recruitment.morale_bonus.get(room.level());
    bonus.map_or(0, |bonus| bonus.saturating_mul(u32::from(room.modules())))
}

/// `sum` capped at `radio_morale_cap`; 0 without `rules.recruitment`.
fn capped_radio_bonus(registry: &Registry, sum: u32) -> i32 {
    let Some(rules) = &registry.rules().recruitment else {
        return 0;
    };
    i32::try_from(sum.min(rules.radio_morale_cap)).unwrap_or(MAX_MORALE)
}

/// True if no aptitude of `resident` is above `aptitude` (effective values, ties included):
/// the condition of the + 20 of the target (GAME_RULES § 3.4), also shown by the interface
/// (`queries::aptitude_fit`).
pub(crate) fn is_best_aptitude(
    registry: &Registry,
    resident: &Resident,
    aptitude: &ContentId,
) -> bool {
    Aptitudes::of(registry).is_best(resident, aptitude)
}

/// Malus of the target shared by every resident: − 20 during a food or water shortage,
/// − 10 while an incident is in progress in the shelter. Computed once per morale step.
fn shelter_malus(state: &GameState, registry: &Registry) -> i32 {
    let rules = registry.rules();
    let shortage = [&rules.food_resource, &rules.water_resource]
        .into_iter()
        .any(|resource| state.stock(resource) <= crate::units::Milli::ZERO);
    let mut malus = 0;
    if shortage {
        malus += SHORTAGE_MALUS;
    }
    if !state.incidents.is_empty() {
        malus += INCIDENT_MALUS;
    }
    malus
}

/// [`target`] with the [`shelter_malus`] already computed. `assigned`: the resident works
/// in a room; `best`: the main aptitude of that room is the best one of the resident.
fn target_with(assigned: bool, best: bool, malus: i32) -> u8 {
    let mut target = TARGET_BASE;
    if assigned {
        target += ASSIGNED_BONUS;
        if best {
            target += BEST_APTITUDE_BONUS;
        }
    }
    target -= malus;
    u8::try_from(target.clamp(0, MAX_MORALE)).unwrap_or(0)
}

/// The aptitudes of the registry, read once per morale step.
struct Aptitudes<'a> {
    /// Identifiers, sorted.
    ids: Vec<&'a ContentId>,
    /// Bounds of the values (`None` without aptitudes).
    bounds: Option<&'a AptitudeBounds>,
}

impl<'a> Aptitudes<'a> {
    fn of(registry: &'a Registry) -> Self {
        Self {
            ids: registry.aptitudes().map(|aptitude| &aptitude.id).collect(),
            bounds: registry.aptitude_bounds(),
        }
    }

    /// True if no aptitude of `resident` is above `aptitude` (effective values).
    ///
    /// Only the aptitudes of the resident are read: one that it does not have is worth
    /// `base_min`, never above an effective value. The identifiers are compared only for
    /// a value above that of `aptitude`, to ignore an aptitude that no pack defines
    /// (docs/PERFORMANCE.md § 9, `bench_offline`).
    fn is_best(&self, resident: &Resident, aptitude: &ContentId) -> bool {
        let Some(bounds) = self.bounds else {
            return false;
        };
        let value = resident.effective_aptitude(aptitude, bounds);
        let above =
            |id: &ContentId, other: u32| other > value && self.ids.binary_search(&id).is_ok();
        if resident.gear.bonus.is_empty() {
            return !resident
                .aptitudes()
                .as_slice()
                .iter()
                .any(|(id, base)| above(id, effective_value(*base, bounds)));
        }
        // With equipment, an aptitude can also rise by its bonus alone.
        let base = resident.aptitudes().as_slice().iter();
        let worn = resident.gear.bonus.as_slice().iter();
        !base
            .chain(worn)
            .any(|(id, _)| above(id, resident.effective_aptitude(id, bounds)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::{ResidentId, RoomId};
    use crate::simulation::Simulation;
    use crate::systems::production;
    use crate::test_support::{fixture_sim, id};
    use crate::units::{Milli, Ms};

    /// New game with a kitchen (room 9, no random incident in `test_minimal`). Resident 3
    /// has every aptitude at 1 but `dexterity`, and morale 50.
    fn sim_with_resident(dexterity: u32) -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let aptitudes: Vec<_> = sim.registry().aptitudes().map(|a| a.id.clone()).collect();
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        for aptitude in aptitudes {
            resident.aptitudes.insert(aptitude, 1);
        }
        resident.aptitudes.insert(id("test:dexterity"), dexterity);
        resident.morale = 50;
        sim
    }

    fn assign(sim: &mut Simulation, room: Option<u32>) {
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: room.map(RoomId),
        })
        .unwrap();
    }

    fn target_of(sim: &Simulation) -> u8 {
        let resident = sim.state().resident(ResidentId(3)).unwrap();
        target(sim.state(), sim.registry(), resident)
    }

    fn morale_of(sim: &Simulation) -> u8 {
        sim.state().resident(ResidentId(3)).unwrap().morale()
    }

    #[test]
    fn target_follows_the_assignment_and_the_aptitudes() {
        let mut sim = sim_with_resident(3);
        // In the entrance, unassigned: 50.
        assert_eq!(target_of(&sim), 50);
        // In the kitchen, dexterity 3 is the best aptitude: 50 + 20 + 10 = 80.
        assign(&mut sim, Some(9));
        assert_eq!(target_of(&sim), 80);
        // A tie counts as the best aptitude.
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        resident.aptitudes.insert(id("test:fortune"), 3);
        assert_eq!(target_of(&sim), 80);
        // Another aptitude above dexterity: 50 + 10 = 60.
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        resident.aptitudes.insert(id("test:fortune"), 4);
        assert_eq!(target_of(&sim), 60);
        // Explicitly in the entrance, which has no aptitude: 50 + 10 = 60.
        assign(&mut sim, Some(1));
        assert_eq!(target_of(&sim), 60);
    }

    #[test]
    fn shortage_of_food_or_water_lowers_the_target() {
        let mut sim = sim_with_resident(3);
        sim.state_mut().stocks.insert(id("test:water"), Milli::ZERO);
        // 50 − 20 = 30.
        assert_eq!(target_of(&sim), 30);
        assign(&mut sim, Some(9));
        // 50 + 20 + 10 − 20 = 60.
        assert_eq!(target_of(&sim), 60);
    }

    #[test]
    fn incident_in_the_shelter_lowers_the_target() {
        let mut sim = sim_with_resident(3);
        assign(&mut sim, Some(9));
        // A fire in the entrance, not in the kitchen: 50 + 20 + 10 − 10 = 70.
        start_fire(&mut sim, 1);
        assert_eq!(target_of(&sim), 70);
        // Unassigned, with water at 0 too: 50 − 20 − 10 = 20.
        assign(&mut sim, None);
        sim.state_mut().stocks.insert(id("test:water"), Milli::ZERO);
        assert_eq!(target_of(&sim), 20);
    }

    fn start_fire(sim: &mut Simulation, room: u32) {
        sim.apply(Command::TestStartIncident {
            room: RoomId(room),
            incident: id("test:fire"),
        })
        .unwrap();
    }

    #[test]
    fn morale_moves_one_point_per_minute_toward_the_target() {
        let mut sim = sim_with_resident(3);
        assign(&mut sim, Some(9));
        // 59 s: not yet; at 60 s: 51.
        sim.advance(Ms::from_seconds(59));
        assert_eq!(morale_of(&sim), 50);
        sim.advance(Ms::from_seconds(1));
        assert_eq!(morale_of(&sim), 51);
        // After 30 minutes: 50 + 30 = 80, the target; it stays there.
        sim.advance(Ms::from_seconds(29 * 60));
        assert_eq!(morale_of(&sim), 80);
        sim.advance(Ms::from_seconds(10 * 60));
        assert_eq!(morale_of(&sim), 80);
        // Unassigned: target 50, it goes down by 1 per minute.
        assign(&mut sim, None);
        sim.advance(Ms::from_seconds(60));
        assert_eq!(morale_of(&sim), 79);
    }

    #[test]
    fn higher_morale_shortens_the_production_cycle() {
        let mut sim = sim_with_resident(3);
        assign(&mut sim, Some(9));
        // Kitchen, base cycle 32 s. Morale 50: factor 7 500; 3 × 10 × 7 500 / 10 000 =
        // 22.5 → 22; 3 200 000 / 122 = 26 229.5 → 26 230 ms.
        let room = sim.state().room(RoomId(9)).unwrap();
        let cycle = production::current_cycle(sim.state(), sim.registry(), room);
        assert_eq!(cycle, Some(Ms::from_millis(26_230)));
        sim.advance(Ms::from_seconds(30 * 60));
        // Morale 80: factor 5 000 + 80 × 50 = 9 000; 3 × 10 × 9 000 / 10 000 = 27;
        // 3 200 000 / 127 = 25 196.85 → 25 197 ms.
        let room = sim.state().room(RoomId(9)).unwrap();
        let cycle = production::current_cycle(sim.state(), sim.registry(), room);
        assert_eq!(cycle, Some(Ms::from_millis(25_197)));
    }
}
