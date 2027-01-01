use std::sync::Arc;

use crate::Command;
use crate::data::defs::{InfestationRules, SpawnDef, SpawnPlace};
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::{IncidentOrigin, Room};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::{Bp, Ms};

const INTERVAL: Ms = Ms::from_seconds(100);

/// The rats of the fixture as vermin of `place`, checked every 100 s and certain, with no
/// other incident; one room with one resident in each of `at` (type, floor, column).
fn infested(place: SpawnPlace, weight: u32, at: &[(&str, u8, u8)]) -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    let rules = sim.rules_mut();
    rules.incident_grace = Ms::ZERO;
    rules.incident_chance = Bp::ZERO;
    rules.raid_chance = Bp::ZERO;
    rules.infestation = Some(InfestationRules {
        check_interval: INTERVAL,
        chance: Bp::from_bp(10_000),
    });
    let rats = Arc::make_mut(sim.registry_mut()).incident_mut(&id("test:rats"));
    rats.spawn = Some(SpawnDef { place, weight });
    sim.state_mut()
        .stocks
        .insert(id("test:cells"), units(10_000));
    for (index, &(def, floor, column)) in at.iter().enumerate() {
        if floor > 0 {
            sim.apply(Command::BuildElevator { floor, column: 3 })
                .unwrap();
        }
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor,
            column,
        })
        .unwrap();
        let room = sim.state().rooms().map(Room::id).max().unwrap();
        let resident = sim.state().residents().nth(index).unwrap().id();
        sim.apply(Command::AssignResident {
            resident,
            room: Some(room),
        })
        .unwrap();
    }
    sim
}

/// Room of the incident started by the first check.
fn first_start(sim: &mut Simulation) -> Option<RoomId> {
    sim.advance(INTERVAL);
    sim.drain_events().iter().find_map(|event| match *event {
        SimEvent::IncidentStarted { room, .. } => Some(room),
        _ => None,
    })
}

#[test]
fn edge_vermin_prefer_the_outermost_room_of_a_floor() {
    let rooms = [
        ("test:generator", 0, 4),
        ("test:water_plant", 0, 7),
        ("test:kitchen", 0, 10),
    ];
    let mut sim = infested(SpawnPlace::Edge, 1_000_000, &rooms);
    let last = sim.state().rooms().map(Room::id).max();
    assert_eq!(first_start(&mut sim), last);
    let (_, incident) = sim.state().incidents().next().unwrap();
    assert_eq!(incident.origin(), IncidentOrigin::Random);
}

#[test]
fn deep_vermin_prefer_the_deepest_floor() {
    let mut sim = infested(
        SpawnPlace::Deep,
        1_000_000,
        &[
            ("test:generator", 1, 4),
            ("test:water_plant", 0, 4),
            ("test:kitchen", 0, 7),
        ],
    );
    let deep = sim
        .state()
        .rooms()
        .find(|room| room.floor() == 1)
        .map(Room::id);
    assert_eq!(first_start(&mut sim), deep);
}

#[test]
fn no_vermin_without_rules_before_the_population_or_in_an_empty_room() {
    let mut without = infested(SpawnPlace::Edge, 4, &[("test:generator", 0, 4)]);
    without.rules_mut().infestation = None;
    assert_eq!(first_start(&mut without), None);

    let mut young = infested(SpawnPlace::Edge, 4, &[("test:generator", 0, 4)]);
    Arc::make_mut(young.registry_mut())
        .incident_mut(&id("test:rats"))
        .min_population = 50;
    assert_eq!(first_start(&mut young), None);

    let mut empty = infested(SpawnPlace::Edge, 4, &[("test:generator", 0, 4)]);
    let resident = empty.state().residents().next().unwrap().id();
    empty
        .apply(Command::AssignResident {
            resident,
            room: None,
        })
        .unwrap();
    assert_eq!(first_start(&mut empty), None);
}
