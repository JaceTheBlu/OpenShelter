//! One unit of `test_minimal` ends 1 800 s: 31 min left cost 2, 30 min cost 1.

use super::*;
use crate::Command;
use crate::ids::ContentId;
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};

fn accelerator() -> ContentId {
    id("test:accelerator")
}

fn sim() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.rules_mut().incident_grace = Ms::from_seconds(1_000_000);
    for (resource, amount) in [("test:cells", 10_000), ("test:accelerator", 5)] {
        sim.state_mut().stocks.insert(id(resource), units(amount));
    }
    sim
}

fn refusal(sim: &mut Simulation, target: AcceleratorTarget) -> &'static str {
    let before = sim.state().hash();
    let error = sim.apply(Command::UseAccelerator { target }).unwrap_err();
    assert_eq!(sim.state().hash(), before);
    error.code()
}

fn use_on(sim: &mut Simulation, target: AcceleratorTarget) -> u32 {
    sim.drain_events();
    let cost = crate::queries::accelerator_cost(sim.state(), sim.registry(), target).unwrap();
    let before = sim.state().stock(&accelerator());
    sim.apply(Command::UseAccelerator { target }).unwrap();
    assert!(
        sim.drain_events()
            .contains(&SimEvent::AcceleratorUsed { cost })
    );
    let spent = before - sim.state().stock(&accelerator());
    assert_eq!(spent, units(cost.into()));
    cost
}

/// Resident 3 coming back, `seconds` before arrival.
fn returning(seconds: u64) -> (Simulation, AcceleratorTarget) {
    let mut sim = sim();
    let resident = ResidentId(3);
    sim.apply(Command::StartExploration {
        resident,
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
    let target = AcceleratorTarget::Expedition(resident);
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
    sim.apply(Command::RecallExplorer { resident }).unwrap();
    let arrives_at = Ms::from_seconds(seconds);
    let expedition = sim.state_mut().expeditions.get_mut(&resident).unwrap();
    expedition.phase = ExpeditionPhase::Returning { arrives_at };
    (sim, target)
}

#[test]
fn the_way_back_of_an_explorer_ends_at_the_next_step() {
    let (mut sim, target) = returning(31 * 60);
    assert_eq!(use_on(&mut sim, target), 2);
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
    sim.advance(Ms::from_millis(100));
    let events = sim.drain_events();
    let resident = ResidentId(3);
    assert!(events.contains(&SimEvent::ExplorerReturned { resident }));
    assert_eq!(cost_of(&sim, target), None);
}

fn cost_of(sim: &Simulation, target: AcceleratorTarget) -> Option<u32> {
    crate::queries::accelerator_cost(sim.state(), sim.registry(), target)
}

#[test]
fn a_started_slice_costs_a_unit() {
    let (mut sim, target) = returning(30 * 60);
    assert_eq!(use_on(&mut sim, target), 1);
}

#[test]
fn unknown_targets_missing_rules_and_empty_stock_are_refused() {
    let (mut sim, target) = returning(31 * 60);
    for unknown in [
        AcceleratorTarget::Expedition(ResidentId(4)),
        AcceleratorTarget::Team(TeamId(999)),
        AcceleratorTarget::Craft(RoomId(999)),
    ] {
        assert_eq!(refusal(&mut sim, unknown), "unknown_target");
    }
    sim.state_mut().stocks.insert(accelerator(), units(1));
    assert_eq!(refusal(&mut sim, target), "not_enough_resource");
    sim.rules_mut().accelerator = None;
    assert_eq!(refusal(&mut sim, target), "accelerator_disabled");
}

#[test]
fn a_team_is_hurried_on_the_way_and_between_rooms_only() {
    let mut sim = sim();
    sim.apply(Command::BuildRoom {
        def: id("test:office"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim.apply(Command::StartQuest {
        quest: id("test:errand"),
        team: vec![ResidentId(3)],
        medkits: 0,
    })
    .unwrap();
    let team = sim.state().quest_teams().next().unwrap().id();
    let target = AcceleratorTarget::Team(team);
    let phase = |sim: &Simulation| sim.state().quest_team(team).unwrap().phase().clone();
    // Outbound.
    assert_eq!(use_on(&mut sim, target), 1);
    sim.advance(Ms::from_millis(100));
    assert!(matches!(phase(&sim), QuestPhase::Dialogue { room: 0, .. }));
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
    sim.apply(Command::QuestChoose { team, option: 0 }).unwrap();
    // Walking.
    assert_eq!(use_on(&mut sim, target), 1);
    sim.advance(Ms::from_millis(100));
    assert!(matches!(phase(&sim), QuestPhase::Dialogue { room: 1, .. }));
    sim.apply(Command::QuestChoose { team, option: 0 }).unwrap();
    // Returning.
    assert_eq!(use_on(&mut sim, target), 1);
    sim.advance(Ms::from_millis(100));
    assert_eq!(sim.state().quest_teams().count(), 0);
}

#[test]
fn a_fight_cannot_be_hurried() {
    let mut sim = sim();
    sim.apply(Command::BuildRoom {
        def: id("test:office"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim.apply(Command::StartQuest {
        quest: id("test:first"),
        team: vec![ResidentId(3)],
        medkits: 0,
    })
    .unwrap();
    let team = sim.state().quest_teams().next().unwrap().id();
    sim.advance(Ms::from_seconds(90));
    let phase = sim.state().quest_team(team).unwrap().phase();
    assert!(matches!(phase, QuestPhase::Combat(_)));
    let target = AcceleratorTarget::Team(team);
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
}

#[test]
fn a_craft_is_ready_at_once() {
    let mut sim = sim();
    sim.apply(Command::BuildRoom {
        def: id("test:workshop"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    let room = sim.state().room_at(4, 0).unwrap().id();
    let target = AcceleratorTarget::Craft(room);
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
    sim.apply(Command::AssignResident {
        resident: ResidentId(3),
        room: Some(room),
    })
    .unwrap();
    sim.apply(Command::TestAdjustStock {
        resource: id("test:scrap"),
        amount: units(100),
    })
    .unwrap();
    sim.apply(Command::TestGiveItem {
        def: id("test:wire"),
    })
    .unwrap();
    let recipe = id("test:coverall");
    sim.state_mut().known_plans.insert(recipe.clone());
    sim.apply(Command::StartCraft { room, recipe }).unwrap();
    // Its time is known before the first step.
    assert!(use_on(&mut sim, target) >= 1);
    assert!(sim.state().craft(room).unwrap().is_ready());
    assert_eq!(refusal(&mut sim, target), "nothing_to_accelerate");
}
