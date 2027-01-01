//! Automatic player of `simulate --player`: a simple, reasonable way to play, made of the
//! commands of a player and of nothing else (docs/BALANCE.md). It is not a rule of the game.
//!
//! Every action is tried with [`Simulation::apply`]: a refused command changes nothing.

mod build;
mod outside;

use std::collections::{BTreeMap, BTreeSet};

use openshelter_core::data::defs::{ItemKind, RoomCategory, RoomDef};
use openshelter_core::ids::{ContentId, ResidentId, RoomId};
use openshelter_core::model::{
    EquipSlot, Expedition, ExpeditionPhase, Resident, Robot, Room, RoomState, Sex,
};
use openshelter_core::queries;
use openshelter_core::units::{Milli, Ms};
use openshelter_core::{Command, Simulation};

/// Production wanted for each unit consumed, in percent, before a producer stops being built.
const WANTED_SUPPLY_PERCENT: i64 = 160;
/// Population capacity after which the player stops building dormitories when the rules set
/// no limit: the size of the reference shelter (docs/PERFORMANCE.md § 2).
const TARGET_CAPACITY: u32 = 200;
/// Currency kept aside when the player upgrades a room, in milli-units.
const UPGRADE_RESERVE: Milli = Milli::from_millis(600_000);
/// Explorers out at the same time.
const MAX_EXPLORERS: usize = 3;
/// Time after which an explorer is called back.
const EXPLORATION_TIME: Ms = Ms::from_seconds(4 * 3_600);
/// Medkits and anti-rads given to an explorer: the most one can carry, as the player may be
/// away for hours (docs/BALANCE.md, R.29).
const EXPLORER_CARE: u32 = 15;
/// Lowest level of an explorer: a beginner does not survive a night outside.
const EXPLORER_MIN_LEVEL: u8 = 10;
/// Medkits given to a quest team.
const QUEST_CARE: u32 = 5;
/// Health left, in percent of the maximum, under which an explorer is called back.
const RECALL_UNDER_PERCENT: i64 = 60;
/// Lowest population before an explorer or a quest team leaves.
const POPULATION_TO_LEAVE: u32 = 9;
/// Health, in percent of the maximum, under which a medkit is used.
const HEAL_UNDER_PERCENT: i64 = 50;

/// Levels asked of the next team for each failure of its quest.
const LEVELS_PER_FAILURE: u32 = 10;

/// What the player remembers between two actions.
#[derive(Debug, Default)]
pub(crate) struct Player {
    /// Residents sent to an incident.
    fighters: BTreeSet<ResidentId>,
    /// Failures of each quest.
    failures: BTreeMap<ContentId, u32>,
    /// Why the last wanted build or upgrade was not possible.
    pub(crate) blocked: BTreeMap<&'static str, u64>,
}

impl Player {
    /// Learns from a failed quest.
    pub(crate) fn quest_failed(&mut self, quest: &ContentId) {
        *self.failures.entry(quest.clone()).or_default() += 1;
    }

    /// One round of actions.
    pub(crate) fn act(&mut self, sim: &mut Simulation) {
        outside::tell_date(sim);
        collect_all(sim);
        take_rewards(sim);
        self.fight_incidents(sim);
        care(sim);
        self.build(sim);
        outside::explore(sim);
        self.quest(sim);
        equip(sim);
        self.assign(sim);
    }

    /// Sends adults into the rooms in trouble, and frees them once it is over.
    fn fight_incidents(&mut self, sim: &mut Simulation) {
        let rooms: Vec<RoomId> = sim.state().incidents().map(|(room, _)| room).collect();
        if rooms.is_empty() {
            for resident in std::mem::take(&mut self.fighters) {
                // Refused for a resident who left or died: nothing to do then.
                let _ = sim.apply(Command::AssignResident {
                    resident,
                    room: None,
                });
            }
            return;
        }
        for room in rooms {
            let present = sim.state().room(room).map_or(0, |r| r.residents().len());
            let mut helpers: Vec<(Milli, ResidentId)> = sim
                .state()
                .residents()
                .filter(|r| r.is_adult() && r.away().is_none() && r.pregnancy().is_none())
                .filter(|r| r.room() != Some(room) && !self.fighters.contains(&r.id()))
                .map(|r| (r.health(), r.id()))
                .collect();
            helpers.sort_by(|a, b| b.cmp(a));
            for (_, resident) in helpers.into_iter().take(4_usize.saturating_sub(present)) {
                let command = Command::AssignResident {
                    resident,
                    room: Some(room),
                };
                if sim.apply(command).is_ok() {
                    self.fighters.insert(resident);
                }
            }
        }
    }

    /// Gives every idle adult a room, then completes the couples of the dormitories.
    fn assign(&self, sim: &mut Simulation) {
        let idle: Vec<ResidentId> = sim
            .state()
            .residents()
            .filter(|r| r.is_adult() && r.away().is_none() && r.room().is_none())
            .map(Resident::id)
            .collect();
        for resident in idle {
            let options = queries::assignment_options(sim.state(), sim.registry(), resident);
            let mut best: Option<(i64, RoomId)> = None;
            for option in options {
                let Some(def) = room_def(sim, option.room) else {
                    continue;
                };
                // The neediest kind of room first, then the best fit, then the emptiest.
                let score = need_of(sim, def) * 100 + i64::from(option.fit.value.unwrap_or(0)) * 10
                    - i64::from(option.residents);
                if def.category != RoomCategory::Entrance
                    && best.is_none_or(|(other, _)| score > other)
                {
                    best = Some((score, option.room));
                }
            }
            if let Some((_, room)) = best {
                let _ = sim.apply(Command::AssignResident {
                    resident,
                    room: Some(room),
                });
            }
        }
        if self.fighters.is_empty() {
            couples(sim);
        }
    }
}

/// Definition of the type of `room`.
fn room_def(sim: &Simulation, room: RoomId) -> Option<&RoomDef> {
    sim.registry().room(sim.state().room(room)?.def())
}

fn collect_all(sim: &mut Simulation) {
    let ready: Vec<RoomId> = sim
        .state()
        .rooms()
        .filter(|r| r.state() == RoomState::Ready)
        .map(Room::id)
        .collect();
    for room in ready {
        let _ = sim.apply(Command::Collect { room });
    }
}

/// Objectives, crates, revivals, finished explorations, visitor and robots.
fn take_rewards(sim: &mut Simulation) {
    let slots = u32::try_from(sim.state().objectives().len()).unwrap_or(0);
    for slot in 0..slots {
        let _ = sim.apply(Command::ClaimObjective { slot });
    }
    let crates: Vec<ContentId> = sim.registry().crates().map(|c| c.id.clone()).collect();
    for supply in crates {
        while sim
            .apply(Command::OpenCrate {
                supply: supply.clone(),
            })
            .is_ok()
        {}
    }
    let fallen: Vec<ResidentId> = sim.state().fallen().map(|f| f.resident().id()).collect();
    for resident in fallen {
        // A fallen who cannot come back (no place, no currency) would hold its expedition.
        if sim.apply(Command::ReviveResident { resident }).is_err() {
            let _ = sim.apply(Command::DismissFallen { resident });
        }
    }
    let home: Vec<ResidentId> = sim
        .state()
        .expeditions()
        .filter(|e| e.phase() == ExpeditionPhase::Returned)
        .map(Expedition::resident)
        .collect();
    for resident in home {
        let _ = sim.apply(Command::ClearExpeditionReport { resident });
    }
    let rooms: Vec<RoomId> = sim.state().rooms().map(Room::id).collect();
    for room in rooms {
        let _ = sim.apply(Command::CatchVisitor { room });
    }
    let robots: Vec<_> = sim.state().robots().map(Robot::id).collect();
    for (floor, robot) in robots.into_iter().enumerate() {
        let floor = u8::try_from(floor).ok();
        let _ = sim.apply(Command::PlaceRobot { robot, floor });
        let _ = sim.apply(Command::RepairRobot { robot });
    }
}

fn care(sim: &mut Simulation) {
    let base = sim.registry().rules().base_max_health;
    let hurt: Vec<(ResidentId, bool, bool)> = sim
        .state()
        .residents()
        .filter(|r| r.away().is_none())
        .map(|r| {
            let max = r.max_health(base).as_millis();
            let low = r.health().as_millis() * 100 < max * HEAL_UNDER_PERCENT;
            let irradiated = r.radiation().as_millis() * 100 > max * 30;
            (r.id(), low, irradiated)
        })
        .collect();
    for (resident, low, irradiated) in hurt {
        if irradiated {
            let _ = sim.apply(Command::UseAntirad { resident });
        }
        if low {
            let _ = sim.apply(Command::UseMedkit { resident });
        }
    }
}

/// How badly a room of type `def` needs staff: 0 to 9.
fn need_of(sim: &Simulation, def: &RoomDef) -> i64 {
    let rules = sim.registry().rules();
    if let Some(production) = &def.production {
        let resource = &production.resource;
        let stock = sim.state().stock(resource).as_millis();
        let capacity = sim
            .state()
            .storage_capacity(resource)
            .map_or(i64::MAX, Milli::as_millis);
        let base = match resource {
            r if r == &rules.power_resource => 7,
            r if r == &rules.water_resource => 6,
            r if r == &rules.food_resource => 5,
            _ => 3,
        };
        return if stock < capacity / 3 { base + 2 } else { base };
    }
    match def.category {
        RoomCategory::Special => 2,
        RoomCategory::Training => 1,
        _ => 0,
    }
}

/// Gives the stored weapons, outfits and pets to those who have none; recycles the rest
/// when the inventory is full.
fn equip(sim: &mut Simulation) {
    let stored: Vec<_> = sim
        .state()
        .items()
        .filter(|item| !sim.state().is_equipped(item.id()))
        .map(|item| (item.id(), item.def().clone()))
        .collect();
    for (item, def) in stored {
        let Some(slot) = sim.registry().item(&def).and_then(|d| match d.kind() {
            ItemKind::Weapon => Some(EquipSlot::Weapon),
            ItemKind::Outfit => Some(EquipSlot::Outfit),
            ItemKind::Pet => Some(EquipSlot::Pet),
            ItemKind::Junk => None,
        }) else {
            continue;
        };
        // The most experienced first: they are the ones who leave.
        let bare = sim
            .state()
            .residents()
            .filter(|r| r.is_adult() && r.away().is_none() && r.equipped(slot).is_none())
            .max_by_key(|r| (r.level(), r.id()))
            .map(Resident::id);
        if let Some(resident) = bare {
            let _ = sim.apply(Command::EquipItem { resident, item });
        } else if sim.state().is_inventory_full() {
            let _ = sim.apply(Command::ScrapItem { item });
        }
    }
}

/// A woman and a man in each dormitory while there is room for a child.
fn couples(sim: &mut Simulation) {
    if sim.state().population() >= sim.state().population_capacity() {
        return;
    }
    let dormitories: Vec<RoomId> = sim
        .state()
        .rooms()
        .filter(|r| {
            sim.registry()
                .room(r.def())
                .is_some_and(|d| d.category == RoomCategory::Housing)
        })
        .map(Room::id)
        .collect();
    for room in dormitories {
        for sex in [Sex::Female, Sex::Male] {
            let state = sim.state();
            let fits = |r: &Resident| r.is_adult() && r.sex() == sex && r.pregnancy().is_none();
            if state.residents().any(|r| r.room() == Some(room) && fits(r)) {
                continue;
            }
            let candidate = state
                .residents()
                .filter(|r| fits(r) && r.away().is_none())
                .filter(|r| r.room().is_none_or(|other| !dorm(sim, other)))
                .map(Resident::id)
                .last();
            if let Some(resident) = candidate {
                let _ = sim.apply(Command::AssignResident {
                    resident,
                    room: Some(room),
                });
            }
        }
    }
}

fn dorm(sim: &Simulation, room: RoomId) -> bool {
    room_def(sim, room).is_some_and(|d| d.category == RoomCategory::Housing)
}
