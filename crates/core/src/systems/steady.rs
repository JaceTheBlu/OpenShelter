//! What the offline progression keeps from one step to the next (docs/PERFORMANCE.md § 9,
//! `bench_offline`): what the systems read in the content of each room, and in the
//! aptitudes of the residents.
//!
//! Offline nobody builds, upgrades, assigns or equips: the [`RoomFacts`] hold for the whole
//! absence. The members of the rooms and their aptitudes change only with the events
//! listed by [`Steady::observe`], after which everything read from the aptitudes is read
//! again. The morale changes at the morale steps only, which add up the factors of each
//! room while they set them.
//!
//! Three systems also remember that they have nothing to do until something changes: the
//! morale when every resident is at its target, the health when nobody can gain or lose
//! any, the family until the next bond, birth or child is due.

use std::collections::BTreeMap;

use crate::data::Registry;
use crate::data::defs::PetBonus;
use crate::data::defs::{AptitudeBounds, ProductionDef, RoomCategory};
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::{Resident, Room};
use crate::state::GameState;
use crate::systems::{pets, production};
use crate::units::{Milli, Ms};

/// What the content says of a room at its level and size. The step reads it in the
/// registry at each use; offline it is read once ([`Steady`]).
pub(crate) struct RoomFacts {
    /// Main aptitude of its type.
    pub aptitude: Option<ContentId>,
    /// Its production or recruitment cycle, if it has one at this level.
    pub cycle: Option<CycleFacts>,
    /// What a collection gives; `None` for a room that produces nothing.
    pub output: Option<OutputFacts>,
    /// True for a radio.
    pub radio: bool,
    /// True for a housing room.
    pub housing: bool,
    /// Time per point of aptitude at the level of a training room; `None` for a room that
    /// trains nothing.
    pub training: Option<Ms>,
    /// Power needed per hour when enabled.
    pub power_need: Milli,
}

/// Parameters of the cycle of a room (GAME_RULES § 4.1).
#[derive(Debug, Clone, Copy)]
pub(crate) struct CycleFacts {
    /// Base duration of a cycle at the level of the room.
    pub base: Ms,
    /// Weight of the aptitude in the cycle formula.
    pub aptitude_weight: u32,
}

/// One collection of a producing room (GAME_RULES § 4.2 and § 4.3).
pub(crate) struct OutputFacts {
    /// Resource produced.
    pub resource: ContentId,
    /// `output(level) × modules`.
    pub produced: Milli,
    /// Bonus currency of the level, if drawn.
    pub bonus_cells: Milli,
    /// The other resources of the same cycle, each with its quantity.
    pub extras: Vec<(ContentId, Milli)>,
}

impl RoomFacts {
    /// The facts of `room`; nothing for an unknown room type.
    pub(crate) fn of(registry: &Registry, room: &Room) -> Self {
        let Some(def) = registry.room(room.def()) else {
            return Self {
                aptitude: None,
                cycle: None,
                output: None,
                radio: false,
                housing: false,
                training: None,
                power_need: Milli::ZERO,
            };
        };
        let level = room.level();
        let modules = i64::from(room.modules());
        let cycle = match (&def.production, &def.recruitment) {
            (Some(production), _) => Some((&production.base_cycle, production.aptitude_weight)),
            (None, Some(recruitment)) => {
                Some((&recruitment.base_cycle, recruitment.aptitude_weight))
            }
            (None, None) => None,
        };
        let cycle = cycle.and_then(|(base, aptitude_weight)| {
            Some(CycleFacts {
                base: *base.get(level)?,
                aptitude_weight,
            })
        });
        let output = def.production.as_ref().map(|production| OutputFacts {
            extras: extra_quantities(production, level, modules),
            resource: production.resource.clone(),
            produced: production.output.get(level).copied().unwrap_or_default() * modules,
            bonus_cells: production
                .bonus_cells
                .get(level)
                .copied()
                .unwrap_or_default(),
        });
        let per_module = def.power_per_hour.get(level).copied();
        Self {
            aptitude: def.aptitude.clone(),
            cycle,
            output,
            radio: def.recruitment.is_some(),
            housing: def.category == RoomCategory::Housing,
            training: def
                .training
                .as_ref()
                .and_then(|training| training.time_per_point.get(level).copied()),
            power_need: per_module.unwrap_or_default() * modules,
        }
    }
}

/// `output(level) × modules` of each of the other resources of `production`.
pub(crate) fn extra_quantities(
    production: &ProductionDef,
    level: u8,
    modules: i64,
) -> Vec<(ContentId, Milli)> {
    production
        .extra_outputs
        .iter()
        .map(|extra| {
            let output = extra.output.get(level).copied().unwrap_or_default();
            (extra.resource.clone(), output * modules)
        })
        .collect()
}

/// Kept values of the offline progression.
pub(crate) struct Steady {
    /// Every room, sorted by identifier (the rooms do not change offline).
    pub rooms: Vec<SteadyRoom>,
    /// For each resident, in the order of the identifiers: the position of its room in
    /// [`Steady::rooms`], and whether the main aptitude of that room is its best one.
    /// Empty until a morale step fills it.
    pub members: Vec<Member>,
    /// What the last morale step read, if it left every resident at its target.
    pub settled: Option<Settled>,
    /// True if the last health step left every resident unable to change without damage.
    pub healthy: bool,
    /// Game time of the next bond to end, birth to happen or child to grow up; `None`:
    /// to be found again.
    pub family_due: Option<Ms>,
    /// True if a due birth found no place: a free one is enough to look again.
    pub birth_waiting: bool,
    /// What the consumption last read in the power of the rooms; `None`: to be read again.
    /// Offline only the consumption enables or disables them.
    pub power: Option<PowerSum>,
    /// What each round outside reads in the aptitudes of its explorer: outside, nothing
    /// changes them.
    pub explorers: BTreeMap<ResidentId, Senses>,
}

/// The power of the rooms.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PowerSum {
    /// Power needed per hour by the enabled rooms.
    pub need: Milli,
    /// True if a room is disabled.
    pub any_disabled: bool,
}

/// Effective values of the aptitudes every exploration round reads.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Senses {
    /// Against radiation.
    pub stamina: u32,
    /// For the finds.
    pub acuity: u32,
    /// For the currency.
    pub luck: u32,
}

/// The inputs of the morale targets that can change without an event: while they do not, a
/// settled shelter stays settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Settled {
    /// Malus of the shelter.
    pub malus: i32,
    /// Bonus of the radios.
    pub radio: i32,
    /// Game time of the first end of a bond.
    pub until: Ms,
}

/// Kept values of one resident.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Member {
    /// The resident.
    pub id: ResidentId,
    /// True after a change of its aptitudes: [`Member::best`] is to be read again.
    pub stale: bool,
    /// Position of its room in [`Steady::rooms`].
    pub room: Option<usize>,
    /// True if the main aptitude of the room is its best one.
    pub best: bool,
}

/// Kept values of one room.
pub(crate) struct SteadyRoom {
    /// The room.
    pub id: RoomId,
    /// What the content says of it.
    pub facts: RoomFacts,
    /// Sums over the members; `None` until first read, and after a change of members or
    /// aptitudes.
    pub crew: Option<CrewSums>,
    /// True if an incident pauses the room; incidents are frozen offline.
    pub blocked: bool,
    /// True once the family system found no couple to form in it; forgotten with the
    /// members, the bonds and the ages.
    pub lonely: bool,
}

/// Sums over the members of a room (see `production::Crew`).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct CrewSums {
    /// Effective main aptitudes.
    pub aptitude: u64,
    /// Effective fortunes.
    pub fortune: u64,
    /// Residents present.
    pub present: u64,
    /// Morale factors, in basis points.
    pub morale: u64,
    /// `production_speed` values of the pets, in basis points.
    pub pets: u64,
}

impl CrewSums {
    /// Adds `resident`, a member of a room whose main aptitude is `main`.
    pub(crate) fn add(
        &mut self,
        resident: &Resident,
        main: Option<&ContentId>,
        fortune: Option<&ContentId>,
        bounds: Option<&AptitudeBounds>,
    ) {
        if let Some(bounds) = bounds {
            let value = |id| u64::from(resident.effective_aptitude(id, bounds));
            if let Some(main) = main {
                self.aptitude = self.aptitude.saturating_add(value(main));
            }
            if let Some(fortune) = fortune {
                self.fortune = self.fortune.saturating_add(value(fortune));
            }
        }
        self.present = self.present.saturating_add(1);
        let pet = pets::value(resident, PetBonus::ProductionSpeed);
        self.pets = self.pets.saturating_add(u64::from(pet));
    }

    /// Adds the morale factor of `resident`.
    pub(crate) fn add_morale(&mut self, resident: &Resident) {
        let factor = u64::from(resident.morale_factor().as_bp());
        self.morale = self.morale.saturating_add(factor);
    }
}

impl Steady {
    /// The rooms of `state`, nothing read in the aptitudes yet.
    pub(crate) fn new(state: &GameState, registry: &Registry) -> Self {
        let rooms = state
            .rooms()
            .map(|room| SteadyRoom {
                id: room.id(),
                facts: RoomFacts::of(registry, room),
                crew: None,
                blocked: production::is_blocked_by_incident(state, registry, room.id()),
                lonely: false,
            })
            .collect();
        Self {
            rooms,
            members: Vec::new(),
            settled: None,
            healthy: false,
            family_due: None,
            birth_waiting: false,
            power: None,
            explorers: BTreeMap::new(),
        }
    }

    /// Position of `room` in [`Steady::rooms`].
    pub(crate) fn index(&self, room: RoomId) -> Option<usize> {
        self.rooms.binary_search_by_key(&room, |room| room.id).ok()
    }

    /// Forgets what the `events` of a step may have changed: a death, an arrival, a child
    /// grown up or a point of aptitude gained change the members or their aptitudes; a
    /// couple or a pregnancy change targets, protections and due times.
    pub(crate) fn observe(&mut self, events: &[SimEvent]) {
        let (mut members, mut family) = (false, false);
        for event in events {
            match event {
                SimEvent::ResidentDied { .. }
                | SimEvent::ResidentArrived { .. }
                | SimEvent::ExplorerReturned { .. }
                | SimEvent::QuestCompleted { .. }
                | SimEvent::QuestAbandoned { .. }
                | SimEvent::QuestFailed { .. }
                | SimEvent::ResidentGrewUp { .. } => members = true,
                &SimEvent::AptitudeTrained { resident, .. } => {
                    self.forget_aptitudes(resident);
                    family = true;
                }
                SimEvent::CoupleFormed { .. } | SimEvent::PregnancyStarted { .. } => {
                    family = true;
                }
                _ => {}
            }
        }
        if members {
            for room in &mut self.rooms {
                room.crew = None;
            }
            self.members.clear();
            self.explorers.clear();
        }
        if members || family {
            self.forget_lonely();
            self.settled = None;
            self.healthy = false;
            self.family_due = None;
        }
    }

    /// Forgets what was read in the aptitudes of `resident`, and the sums of its room: a
    /// point of training changes nothing else, and happens dozens of times in a day away.
    fn forget_aptitudes(&mut self, resident: ResidentId) {
        self.explorers.remove(&resident);
        let found = self
            .members
            .binary_search_by_key(&resident, |member| member.id);
        let member = found.ok().and_then(|at| self.members.get_mut(at));
        let Some(member) = member else {
            return;
        };
        member.stale = true;
        if let Some(room) = member.room.and_then(|at| self.rooms.get_mut(at)) {
            room.crew = None;
        }
    }

    /// Forgets the rooms found without a couple to form.
    pub(crate) fn forget_lonely(&mut self) {
        for room in &mut self.rooms {
            room.lonely = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use crate::Command;
    use crate::data::load_packs;
    use crate::ids::{ResidentId, RoomId};
    use crate::model::{Resident, Room};
    use crate::save;
    use crate::simulation::Simulation;
    use crate::test_support::{id, units};
    use crate::units::{Milli, Ms};

    /// The reference shelter of the benchmarks: every system of the offline progression
    /// has something to do in it.
    fn reference() -> Simulation {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let registry = Arc::new(load_packs(&root.join("../../packs")).unwrap().registry);
        let text = include_str!("../../benches/fixtures/reference_save.json");
        Simulation::from_save(registry, save::from_json(text).unwrap()).unwrap()
    }

    /// Moves residents around, evicts some and empties or refills stocks.
    fn shake(sim: &mut Simulation, round: usize) {
        let residents: Vec<ResidentId> = sim.state().residents().map(Resident::id).collect();
        let rooms: Vec<RoomId> = sim.state().rooms().map(Room::id).collect();
        for (index, &resident) in residents.iter().enumerate().skip(round).step_by(7) {
            let room = rooms.get((index + round) % rooms.len()).copied();
            // Refused for a full room or a child: that changes nothing.
            let command = if index % 5 == 0 {
                Command::EvictResident { resident }
            } else {
                Command::AssignResident { resident, room }
            };
            let _ = sim.apply(command);
        }
        for (place, resource) in ["base:food", "base:water", "base:cells"]
            .into_iter()
            .enumerate()
        {
            let stock = sim.state().stock(&id(resource));
            let amount = if (round + place).is_multiple_of(3) {
                Milli::ZERO - stock
            } else {
                units(500)
            };
            let _ = sim.apply(Command::TestAdjustStock {
                resource: id(resource),
                amount,
            });
        }
    }

    /// Sends the workers of the power rooms away, or back.
    fn staff_generators(sim: &mut Simulation, crews: &[(RoomId, ResidentId)], working: bool) {
        for &(room, resident) in crews {
            let room = working.then_some(room);
            let _ = sim.apply(Command::AssignResident { resident, room });
        }
    }

    #[test]
    fn kept_power_sums_follow_the_shortages() {
        let mut kept = reference();
        let mut read = reference();
        let crews: Vec<(RoomId, ResidentId)> = kept
            .state()
            .rooms()
            .filter(|room| room.def() == &id("base:generator"))
            .flat_map(|room| room.residents().iter().map(|&r| (room.id(), r)))
            .collect();
        let power = id("base:power");
        for (round, working) in [false, true, false, true].into_iter().enumerate() {
            for sim in [&mut kept, &mut read] {
                staff_generators(sim, &crews, working);
                let amount = Milli::ZERO - sim.state().stock(&power);
                sim.apply(Command::TestAdjustStock {
                    resource: power.clone(),
                    amount,
                })
                .unwrap();
            }
            let away = Ms::from_millis(7_200_000);
            assert_eq!(kept.catch_up(away), read.catch_up_reading_every_step(away));
            assert_eq!(kept.state(), read.state(), "round {round}");
        }
    }

    #[test]
    fn kept_values_change_nothing_in_the_offline_progression() {
        let mut kept = reference();
        let mut read = reference();
        // Away times that start and end off the minute, short and long.
        let away = [
            59_900, 3_600_000, 11_854_300, 86_400_000, 1_234_567, 40_000_000,
        ];
        for (round, away) in away.into_iter().enumerate() {
            let away = Ms::from_millis(away);
            assert_eq!(kept.catch_up(away), read.catch_up_reading_every_step(away));
            assert_eq!(kept.state(), read.state(), "round {round}");
            assert_eq!(kept.rng(), read.rng(), "round {round}");
            for sim in [&mut kept, &mut read] {
                sim.advance(Ms::from_millis(90_100));
                shake(sim, round);
            }
        }
    }
}
