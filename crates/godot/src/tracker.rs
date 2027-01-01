//! Incremental snapshot (docs/PERFORMANCE.md § 5): what changed since the last snapshot.
//!
//! The [`Tracker`] keeps the last values sent to the display and compares them with the
//! running game: only the rooms, elevators, residents and incidents that changed are
//! converted. The comparison is done on the core values, before any conversion, so an
//! unchanged entity costs no allocation. Plain Rust, tested by `cargo test`; contains no
//! game rule (it only compares values).

use std::collections::BTreeMap;

use openshelter_core::GameState;
use openshelter_core::data::Registry;
use openshelter_core::ids::{ContentId, ElevatorId, ItemId, ResidentId, RobotId, RoomId, TeamId};
use openshelter_core::model::{
    Elevator, EquipSlot, Expedition, ExpeditionPhase, Fallen, Incident, LootBag, ObjectiveSlot,
    QuestTeam, Resident, Robot, Room,
};
use openshelter_core::queries;
use openshelter_core::units::Ms;
use serde_json::{Map, Value};

use crate::{extras, outside, residents, snapshot};

/// What the display already knows of a room, except the progress of its cycle (sent
/// apart, in `progress`, because it changes at every step).
#[derive(Debug, Clone, PartialEq, Eq)]
struct RoomSeen {
    def: ContentId,
    floor: u8,
    column: u8,
    modules: u8,
    level: u8,
    state: &'static str,
    powered: bool,
    residents: Vec<ResidentId>,
    incident: Option<ContentId>,
    courtship: Option<(ResidentId, ResidentId)>,
    theme: Option<ContentId>,
    craft: Option<(ContentId, bool)>,
}

/// The two residents of the courtship of `room`.
fn couple(room: RoomId, state: &GameState) -> Option<(ResidentId, ResidentId)> {
    state
        .courtship(room)
        .map(|courtship| (courtship.female, courtship.male))
}

impl RoomSeen {
    fn of(room: &Room, state: &GameState) -> Self {
        Self {
            def: room.def().clone(),
            floor: room.floor(),
            column: room.column(),
            modules: room.modules(),
            level: room.level(),
            state: snapshot::room_state_name(room.state()),
            powered: room.is_powered(),
            residents: room.residents().iter().copied().collect(),
            incident: state.incident(room.id()).map(|i| i.def().clone()),
            courtship: couple(room.id(), state),
            theme: room.theme().cloned(),
            craft: state
                .craft(room.id())
                .map(|craft| (craft.recipe().clone(), craft.is_ready())),
        }
    }

    fn matches(&self, room: &Room, state: &GameState) -> bool {
        self.def == *room.def()
            && self.floor == room.floor()
            && self.column == room.column()
            && self.modules == room.modules()
            && self.level == room.level()
            && self.state == snapshot::room_state_name(room.state())
            && self.powered == room.is_powered()
            && self.residents.iter().eq(room.residents().iter())
            && self.incident.as_ref() == state.incident(room.id()).map(Incident::def)
            && self.courtship == couple(room.id(), state)
            && self.theme.as_ref() == room.theme()
            && self.craft.as_ref().map(|(recipe, ready)| (recipe, *ready))
                == state
                    .craft(room.id())
                    .map(|craft| (craft.recipe(), craft.is_ready()))
    }
}

/// What the display already knows of an exploration: its journal is only counted (it only
/// grows, and its entries are asked by a query).
#[derive(Debug, Clone, PartialEq, Eq)]
struct ExpeditionSeen {
    started: Ms,
    phase: ExpeditionPhase,
    rounds: u32,
    medkits: u32,
    antirads: u32,
    journal: (usize, u32),
    loot: LootBag,
}

impl ExpeditionSeen {
    fn of(expedition: &Expedition) -> Self {
        Self {
            started: expedition.started(),
            phase: expedition.phase(),
            rounds: expedition.rounds(),
            medkits: expedition.medkits(),
            antirads: expedition.antirads(),
            journal: journal_size(expedition),
            loot: expedition.loot().clone(),
        }
    }

    fn matches(&self, expedition: &Expedition) -> bool {
        self.started == expedition.started()
            && self.phase == expedition.phase()
            && self.rounds == expedition.rounds()
            && self.medkits == expedition.medkits()
            && self.antirads == expedition.antirads()
            && self.journal == journal_size(expedition)
            && self.loot == *expedition.loot()
    }
}

fn journal_size(expedition: &Expedition) -> (usize, u32) {
    let journal = expedition.journal();
    (journal.entries().len(), journal.dropped())
}

/// True if the display needs nothing new about `resident`. The advance of a training changes
/// at every step and is not shown in the snapshot: a resident in training is compared field
/// by field, without it.
fn same_resident(seen: &Resident, resident: &Resident, registry: &Registry) -> bool {
    if seen.training_elapsed() == resident.training_elapsed() {
        return seen == resident;
    }
    seen.first_name() == resident.first_name()
        && seen.last_name() == resident.last_name()
        && seen.sex() == resident.sex()
        && seen.look() == resident.look()
        && seen.level() == resident.level()
        && seen.xp() == resident.xp()
        && seen.morale() == resident.morale()
        && seen.health() == resident.health()
        && seen.radiation() == resident.radiation()
        && seen.health_gained() == resident.health_gained()
        && seen.room() == resident.room()
        && seen.rarity() == resident.rarity()
        && seen.stage() == resident.stage()
        && seen.parents() == resident.parents()
        && seen.bond() == resident.bond()
        && seen.pregnancy() == resident.pregnancy()
        && seen.away() == resident.away()
        && seen.equipped(EquipSlot::Weapon) == resident.equipped(EquipSlot::Weapon)
        && seen.equipped(EquipSlot::Outfit) == resident.equipped(EquipSlot::Outfit)
        && seen.equipped(EquipSlot::Pet) == resident.equipped(EquipSlot::Pet)
        && registry
            .aptitudes()
            .all(|a| seen.base_aptitude(&a.id) == resident.base_aptitude(&a.id))
}

/// Last values sent to the display. A new tracker knows nothing: its first
/// [`Tracker::changes`] lists everything (a full snapshot).
#[derive(Debug, Default)]
pub struct Tracker {
    rooms: BTreeMap<RoomId, RoomSeen>,
    elevators: BTreeMap<ElevatorId, Elevator>,
    residents: BTreeMap<ResidentId, Resident>,
    incidents: BTreeMap<RoomId, Incident>,
    fallen: BTreeMap<ResidentId, Fallen>,
    items: BTreeMap<ItemId, (ContentId, Option<ResidentId>)>,
    expeditions: BTreeMap<ResidentId, ExpeditionSeen>,
    teams: BTreeMap<TeamId, QuestTeam>,
    robots: BTreeMap<RobotId, Robot>,
    objectives: Option<ObjectivesSeen>,
}

/// What the daily objectives are built from: the slots, the counter each one reads and the
/// mode (it scales the rewards).
#[derive(Debug, PartialEq, Eq)]
struct ObjectivesSeen {
    slots: Vec<ObjectiveSlot>,
    counters: Vec<u64>,
    mode: Option<ContentId>,
}

impl ObjectivesSeen {
    fn of(state: &GameState, registry: &Registry) -> Self {
        let counters = state
            .objectives()
            .iter()
            .map(|slot| {
                slot.objective()
                    .and_then(|id| registry.objective(id))
                    .map_or(0, |def| state.stat(def.stat.as_str()))
            })
            .collect();
        Self {
            slots: state.objectives().to_vec(),
            counters,
            mode: queries::current_mode(state, registry).cloned(),
        }
    }
}

/// Identifiers of the entities of one kind that changed (or appeared), and of those that
/// disappeared.
struct Diff<K> {
    changed: Vec<K>,
    removed: Vec<K>,
}

/// What changed, by kind of entity (incidents by room).
struct Diffs {
    rooms: Diff<RoomId>,
    elevators: Diff<ElevatorId>,
    residents: Diff<ResidentId>,
    incidents: Diff<RoomId>,
    fallen: Diff<ResidentId>,
    items: Diff<ItemId>,
    expeditions: Diff<ResidentId>,
    teams: Diff<TeamId>,
    robots: Diff<RobotId>,
}

impl Tracker {
    /// Snapshot of what changed in `state` since the last call, then remembers `state`.
    ///
    /// Format (docs/ARCHITECTURE.md § 6): the fields of [`snapshot::base_header`], then for
    /// `rooms`, `elevators`, `residents`, `incidents` and `fallen` (and `items`) the list of the changed or new
    /// entities and `removed_<kind>` the identifiers of those gone (incidents: their
    /// room), and `progress`, the cycle progress of every producing room, and `craft_progress`, that of
    /// every workshop.
    pub fn changes(&mut self, state: &GameState, registry: &Registry) -> Value {
        let owners = snapshot::item_owners(state);
        let Diffs {
            rooms,
            elevators,
            residents,
            incidents,
            fallen,
            items,
            expeditions,
            teams,
            robots,
        } = self.compare(state, registry, &owners);
        let mut out = snapshot::base_header(state, registry);
        let objectives = Some(ObjectivesSeen::of(state, registry));
        if self.objectives != objectives {
            self.objectives = objectives;
            let json = extras::objectives(state, registry);
            out.insert("objectives".to_owned(), json);
        }
        let room_json = |id: &RoomId| {
            state
                .room(*id)
                .map(|room| snapshot::room_to_json(state, registry, room))
        };
        insert(&mut out, "rooms", &rooms, room_json, |id| id.0);
        let elevator_json = |id: &ElevatorId| state.elevator(*id).map(snapshot::elevator_to_json);
        insert(&mut out, "elevators", &elevators, elevator_json, |id| id.0);
        let resident_json = |id: &ResidentId| {
            state
                .resident(*id)
                .map(|resident| residents::resident_to_json(state, registry, resident))
        };
        insert(&mut out, "residents", &residents, resident_json, |id| id.0);
        let incident_json = |id: &RoomId| {
            state
                .incident(*id)
                .map(|incident| snapshot::incident_to_json(state, registry, *id, incident))
        };
        insert(&mut out, "incidents", &incidents, incident_json, |id| id.0);
        let fallen_json = |id: &ResidentId| {
            state
                .fallen_resident(*id)
                .map(|fallen| residents::fallen_to_json(state, registry, fallen))
        };
        insert(&mut out, "fallen", &fallen, fallen_json, |id| id.0);
        let item_json = |id: &ItemId| {
            state
                .item(*id)
                .map(|item| snapshot::item_to_json(item, owners.get(id).copied()))
        };
        insert(&mut out, "items", &items, item_json, |id| id.0);
        let expedition_json =
            |id: &ResidentId| state.expedition(*id).map(outside::expedition_to_json);
        insert(
            &mut out,
            "expeditions",
            &expeditions,
            expedition_json,
            |id| id.0,
        );
        let team_json = |id: &TeamId| state.quest_team(*id).map(outside::team_to_json);
        insert(&mut out, "teams", &teams, team_json, |id| id.0);
        let robot_json = |id: &RobotId| state.robot(*id).map(extras::robot_to_json);
        insert(&mut out, "robots", &robots, robot_json, |id| id.0);
        let craft_progress: Vec<Value> = state
            .crafts()
            .map(|(room, craft)| snapshot::craft_progress_to_json(room, craft))
            .collect();
        out.insert("craft_progress".to_owned(), Value::Array(craft_progress));
        let progress: Vec<Value> = state
            .rooms()
            .filter_map(snapshot::progress_to_json)
            .collect();
        out.insert("progress".to_owned(), Value::Array(progress));
        Value::Object(out)
    }

    /// Compares every entity of `state` with what was sent, and remembers `state`.
    fn compare(
        &mut self,
        state: &GameState,
        registry: &Registry,
        owners: &BTreeMap<ItemId, ResidentId>,
    ) -> Diffs {
        let rooms = diff(
            &mut self.rooms,
            state.rooms().map(|room| (room.id(), room)),
            |seen, room| seen.matches(room, state),
            |room| RoomSeen::of(room, state),
        );
        let elevators = diff(
            &mut self.elevators,
            state.elevators().map(|elevator| (elevator.id(), elevator)),
            |seen, elevator| seen == *elevator,
            |elevator| (*elevator).clone(),
        );
        let residents = diff(
            &mut self.residents,
            state.residents().map(|resident| (resident.id(), resident)),
            |seen, resident| same_resident(seen, resident, registry),
            |resident| (*resident).clone(),
        );
        let incidents = diff(
            &mut self.incidents,
            state.incidents(),
            |seen, incident| seen == *incident,
            |incident| (*incident).clone(),
        );
        let fallen = diff(
            &mut self.fallen,
            state
                .fallen()
                .map(|fallen| (fallen.resident().id(), fallen)),
            |seen, fallen| seen == *fallen,
            |fallen| (*fallen).clone(),
        );
        let items = diff(
            &mut self.items,
            state.items().map(|item| {
                let owner = owners.get(&item.id()).copied();
                (item.id(), (item.def(), owner))
            }),
            |seen, (def, owner)| seen.0 == **def && seen.1 == *owner,
            |(def, owner)| ((*def).clone(), *owner),
        );
        let expeditions = diff(
            &mut self.expeditions,
            state.expeditions().map(|e| (e.resident(), e)),
            |seen, expedition| seen.matches(expedition),
            |expedition| ExpeditionSeen::of(expedition),
        );
        let teams = diff(
            &mut self.teams,
            state.quest_teams().map(|team| (team.id(), team)),
            |seen, team| seen == *team,
            |team| (*team).clone(),
        );
        let robots = diff(
            &mut self.robots,
            state.robots().map(|robot| (robot.id(), robot)),
            |seen, robot| seen == *robot,
            |robot| (*robot).clone(),
        );
        Diffs {
            rooms,
            elevators,
            residents,
            incidents,
            fallen,
            items,
            expeditions,
            teams,
            robots,
        }
    }
}

/// Compares `seen` with `current`, updates `seen` and returns what changed. `same` tells
/// whether a value is unchanged, `keep` makes the value to remember.
fn diff<K: Ord + Copy, S, C>(
    seen: &mut BTreeMap<K, S>,
    current: impl Iterator<Item = (K, C)>,
    same: impl Fn(&S, &C) -> bool,
    keep: impl Fn(&C) -> S,
) -> Diff<K> {
    let mut changed = Vec::new();
    let mut present = Vec::new();
    for (id, value) in current {
        present.push(id);
        if seen.get(&id).is_some_and(|old| same(old, &value)) {
            continue;
        }
        seen.insert(id, keep(&value));
        changed.push(id);
    }
    // `current` comes from a `BTreeMap`: `present` is sorted.
    let mut removed = Vec::new();
    seen.retain(|id, _| {
        let kept = present.binary_search(id).is_ok();
        if !kept {
            removed.push(*id);
        }
        kept
    });
    Diff { changed, removed }
}

/// Adds `<kind>` (the changed entities, converted by `to_json`) and `removed_<kind>` (the
/// identifiers, converted by `raw`) to `out`.
fn insert<K>(
    out: &mut Map<String, Value>,
    kind: &str,
    diff: &Diff<K>,
    to_json: impl Fn(&K) -> Option<Value>,
    raw: impl Fn(&K) -> u32,
) {
    let changed: Vec<Value> = diff.changed.iter().filter_map(to_json).collect();
    let removed: Vec<Value> = diff.removed.iter().map(|id| Value::from(raw(id))).collect();
    out.insert(kind.to_owned(), Value::Array(changed));
    out.insert(format!("removed_{kind}"), Value::Array(removed));
}

#[cfg(test)]
mod tests {
    use openshelter_core::test_support::{fixture_sim, id};
    use openshelter_core::{Command, Simulation};
    use serde_json::json;

    use super::*;

    fn changes(tracker: &mut Tracker, sim: &Simulation) -> Value {
        tracker.changes(sim.state(), sim.registry())
    }

    fn ids(changes: &Value, kind: &str) -> Vec<u64> {
        changes[kind]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| entry.get("id").unwrap_or(&entry["room"]).as_u64().unwrap())
            .collect()
    }

    fn removed(changes: &Value, kind: &str) -> Vec<u64> {
        let key = format!("removed_{kind}");
        changes[key.as_str()]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_u64().unwrap())
            .collect()
    }

    fn build_generator(sim: &mut Simulation) {
        // test_minimal: the first room built gets the identifier 9.
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
    }

    #[test]
    fn first_changes_list_everything() {
        let sim = fixture_sim("test_minimal");
        let first = changes(&mut Tracker::default(), &sim);
        // New game: the entrance (1), the elevator (2) and 6 residents (3 to 8).
        assert_eq!(ids(&first, "rooms"), [1]);
        assert_eq!(ids(&first, "elevators"), [2]);
        assert_eq!(ids(&first, "residents"), [3, 4, 5, 6, 7, 8]);
        assert_eq!(ids(&first, "incidents"), Vec::<u64>::new());
        assert_eq!(first["progress"], json!([]));
        for kind in ["rooms", "elevators", "residents", "incidents", "fallen"] {
            assert_eq!(removed(&first, kind), Vec::<u64>::new(), "{kind}");
        }
    }

    #[test]
    fn unchanged_game_gives_only_the_header() {
        let mut sim = fixture_sim("test_minimal");
        let mut tracker = Tracker::default();
        changes(&mut tracker, &sim);
        sim.advance(Ms::from_millis(500));
        let next = changes(&mut tracker, &sim);
        assert_eq!(next["time_ms"], json!(500));
        for kind in ["rooms", "elevators", "residents", "incidents", "fallen"] {
            assert_eq!(ids(&next, kind), Vec::<u64>::new(), "{kind}");
        }
    }

    #[test]
    fn built_room_is_the_only_change() {
        let mut sim = fixture_sim("test_minimal");
        let mut tracker = Tracker::default();
        changes(&mut tracker, &sim);
        build_generator(&mut sim);
        let next = changes(&mut tracker, &sim);
        assert_eq!(ids(&next, "rooms"), [9]);
        assert_eq!(ids(&next, "residents"), Vec::<u64>::new());
        // 1 000 cells − 100 for the first generator.
        assert_eq!(next["stocks"]["test:cells"], json!(900.0));
    }

    #[test]
    fn assignment_and_cycle_are_reported() {
        let mut sim = fixture_sim("test_minimal");
        build_generator(&mut sim);
        let mut tracker = Tracker::default();
        changes(&mut tracker, &sim);
        sim.apply(Command::AssignResident {
            resident: openshelter_core::ids::ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        let assigned = changes(&mut tracker, &sim);
        assert_eq!(ids(&assigned, "rooms"), [9]);
        assert_eq!(ids(&assigned, "residents"), [3]);
        // The cycle starts at the next step: the room becomes `producing`.
        sim.advance(Ms::from_millis(100));
        let started = changes(&mut tracker, &sim);
        assert_eq!(ids(&started, "rooms"), [9]);
        assert_eq!(started["rooms"][0]["state"], json!("producing"));
        assert_eq!(ids(&started, "progress"), [9]);
        // Only the progress changes afterwards.
        sim.advance(Ms::from_millis(100));
        let running = changes(&mut tracker, &sim);
        assert_eq!(ids(&running, "rooms"), Vec::<u64>::new());
        assert_eq!(ids(&running, "progress"), [9]);
        let before = started["progress"][0]["elapsed_ms"].as_u64().unwrap();
        let after = running["progress"][0]["elapsed_ms"].as_u64().unwrap();
        assert!(after > before);
    }

    #[test]
    fn fallen_are_listed_then_removed() {
        let mut sim = crate::residents::tests::phase_two_sim();
        let mut tracker = Tracker::default();
        let first = changes(&mut tracker, &sim);
        assert_eq!(ids(&first, "fallen"), [3]);
        sim.apply(Command::DismissFallen {
            resident: openshelter_core::ids::ResidentId(3),
        })
        .unwrap();
        let next = changes(&mut tracker, &sim);
        assert_eq!(removed(&next, "fallen"), [3]);
        assert_eq!(ids(&next, "fallen"), Vec::<u64>::new());
    }

    #[test]
    fn the_advance_of_a_training_alone_is_not_a_change() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:gym"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.apply(Command::AssignResident {
            resident: openshelter_core::ids::ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        sim.advance(Ms::from_millis(100));
        let mut tracker = Tracker::default();
        changes(&mut tracker, &sim);
        sim.advance(Ms::from_millis(100));
        let next = changes(&mut tracker, &sim);
        assert_eq!(ids(&next, "residents"), Vec::<u64>::new());
    }

    #[test]
    fn destroyed_room_is_removed() {
        let mut sim = fixture_sim("test_minimal");
        build_generator(&mut sim);
        let mut tracker = Tracker::default();
        changes(&mut tracker, &sim);
        sim.apply(Command::DestroyRoom { room: RoomId(9) }).unwrap();
        let next = changes(&mut tracker, &sim);
        assert_eq!(ids(&next, "rooms"), Vec::<u64>::new());
        assert_eq!(removed(&next, "rooms"), [9]);
    }

    #[test]
    fn incident_is_added_then_removed_when_resolved() {
        let mut sim = fixture_sim("test_minimal");
        let mut tracker = Tracker::default();
        for resident in [3, 4] {
            sim.apply(Command::AssignResident {
                resident: openshelter_core::ids::ResidentId(resident),
                room: Some(RoomId(1)),
            })
            .unwrap();
        }
        changes(&mut tracker, &sim);
        sim.apply(Command::TestStartIncident {
            room: RoomId(1),
            incident: id("test:fire"),
        })
        .unwrap();
        let started = changes(&mut tracker, &sim);
        assert_eq!(ids(&started, "incidents"), [1]);
        assert_eq!(ids(&started, "rooms"), [1]);
        assert_eq!(started["rooms"][0]["incident"], json!("test:fire"));
        // Fire of 60 points; two residents deal at least 1 point per second each: resolved
        // within 30 s (nothing to spread to: the entrance only touches the elevator).
        sim.advance(Ms::from_seconds(40));
        let resolved = changes(&mut tracker, &sim);
        assert_eq!(removed(&resolved, "incidents"), [1]);
        assert_eq!(resolved["rooms"][0]["incident"], json!(null));
    }
}
