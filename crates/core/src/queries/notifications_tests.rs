//! Tests of the notification forecast (GAME_RULES § 12.9).

use super::{Forecast, ForecastKind, ForecastSubject, notification_forecast};
use crate::Command;
use crate::ids::{ResidentId, RobotId, RoomId};
use crate::model::{ExpeditionPhase, Pregnancy, QuestPhase, RoomState, Stage};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::Ms;

/// The generator (room 9) with resident 3 at work, after one second.
fn sim() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim.apply(Command::AssignResident {
        resident: ResidentId(3),
        room: Some(RoomId(9)),
    })
    .unwrap();
    sim.advance(Ms::from_seconds(1));
    sim
}

fn of_kind(sim: &Simulation, kind: ForecastKind) -> Vec<(Ms, Option<ForecastSubject>)> {
    let before = sim.state().hash();
    let list = notification_forecast(sim.state(), sim.registry());
    assert_eq!(sim.state().hash(), before);
    assert!(list.is_sorted_by_key(|f: &Forecast| f.delay));
    list.into_iter()
        .filter(|f| f.kind == kind)
        .map(|f| (f.delay, f.subject))
        .collect()
}

#[test]
fn a_running_cycle_is_forecast_to_its_end() {
    let sim = sim();
    let RoomState::Producing { elapsed, cycle } = sim.state().room(RoomId(9)).unwrap().state()
    else {
        panic!("not producing");
    };
    let expected = (
        cycle.checked_sub(elapsed).unwrap(),
        Some(ForecastSubject::Room(RoomId(9))),
    );
    assert_eq!(of_kind(&sim, ForecastKind::ProductionReady), [expected]);
    // The forecast is exact.
    let mut later = sim;
    // In whole steps of 100 ms.
    let steps = expected.0.as_millis().div_ceil(100);
    later.advance(Ms::from_millis((steps - 1) * 100));
    let room = |sim: &Simulation| sim.state().room(RoomId(9)).unwrap().state();
    assert_ne!(room(&later), RoomState::Ready);
    later.advance(Ms::from_millis(100));
    assert_eq!(room(&later), RoomState::Ready);
}

#[test]
fn a_craft_is_forecast_to_its_end() {
    let mut sim = sim();
    assert_eq!(of_kind(&sim, ForecastKind::CraftReady), []);
    sim.apply(Command::BuildRoom {
        def: id("test:workshop"),
        floor: 0,
        column: 7,
    })
    .unwrap();
    let room = sim.state().room_at(7, 0).unwrap().id();
    sim.apply(Command::AssignResident {
        resident: ResidentId(4),
        room: Some(room),
    })
    .unwrap();
    sim.state_mut().stocks.insert(id("test:scrap"), units(100));
    sim.apply(Command::TestGiveItem {
        def: id("test:wire"),
    })
    .unwrap();
    let recipe = id("test:coverall");
    sim.state_mut().known_plans.insert(recipe.clone());
    sim.apply(Command::StartCraft { room, recipe }).unwrap();
    // Forecast before its first step, then against what the step shows.
    let first = of_kind(&sim, ForecastKind::CraftReady)[0].0;
    sim.advance(Ms::from_millis(100));
    let craft = sim.state().craft(room).unwrap();
    assert_eq!(first, craft.cycle());
    let left = craft.cycle().checked_sub(craft.elapsed()).unwrap();
    let expected = (left, Some(ForecastSubject::Room(room)));
    assert_eq!(of_kind(&sim, ForecastKind::CraftReady), [expected]);
}

#[test]
fn an_explorer_is_forecast_once_on_its_way_back() {
    let mut sim = sim();
    let resident = ResidentId(4);
    sim.apply(Command::StartExploration {
        resident,
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
    sim.advance(Ms::from_seconds(120));
    assert_eq!(of_kind(&sim, ForecastKind::ExplorerReturned), []);
    sim.apply(Command::RecallExplorer { resident }).unwrap();
    let phase = sim.state().expedition(resident).unwrap().phase();
    let ExpeditionPhase::Returning { arrives_at } = phase else {
        panic!("not returning");
    };
    let delay = arrives_at.checked_sub(sim.state().time()).unwrap();
    let expected = (delay, Some(ForecastSubject::Resident(resident)));
    assert_eq!(of_kind(&sim, ForecastKind::ExplorerReturned), [expected]);
}

#[test]
fn a_team_on_its_way_is_forecast() {
    let mut sim = sim();
    sim.state_mut()
        .stocks
        .insert(id("test:cells"), units(10_000));
    sim.apply(Command::BuildRoom {
        def: id("test:office"),
        floor: 0,
        column: 7,
    })
    .unwrap();
    sim.apply(Command::StartQuest {
        quest: id("test:errand"),
        team: vec![ResidentId(4)],
        medkits: 0,
    })
    .unwrap();
    let team = sim.state().quest_teams().next().unwrap();
    let QuestPhase::Outbound { arrives_at } = team.phase() else {
        panic!("not on its way");
    };
    let team = team.id();
    let delay = arrives_at.checked_sub(sim.state().time()).unwrap();
    let expected = (delay, Some(ForecastSubject::Team(team)));
    assert_eq!(of_kind(&sim, ForecastKind::QuestArrived), [expected]);
}

#[test]
fn births_need_a_place_and_children_grow() {
    let mut sim = sim();
    let mother = ResidentId(4);
    let child = ResidentId(5);
    let state = sim.state_mut();
    state.residents.get_mut(&mother).unwrap().pregnancy = Some(Pregnancy {
        father: ResidentId(3),
        father_rarity: None,
        due: Ms::from_seconds(100),
        father_pet_bonus: 0,
    });
    state.residents.get_mut(&child).unwrap().stage = Stage::Child {
        grows_at: Ms::from_seconds(200),
    };
    let grown = (
        Ms::from_seconds(199),
        Some(ForecastSubject::Resident(child)),
    );
    assert_eq!(of_kind(&sim, ForecastKind::ChildGrown), [grown]);
    let places = sim.state().population() < sim.state().population_capacity();
    let born = (
        Ms::from_seconds(99),
        Some(ForecastSubject::Resident(mother)),
    );
    let expected = if places { vec![born] } else { Vec::new() };
    assert_eq!(of_kind(&sim, ForecastKind::Birth), expected);
}

#[test]
fn the_next_objective_and_the_robots_are_forecast() {
    let mut sim = sim();
    assert_eq!(of_kind(&sim, ForecastKind::ObjectiveRerollReady), []);
    sim.apply(Command::RerollObjective { slot: 0 }).unwrap();
    let cooldown = (Ms::from_seconds(3_600), None);
    assert_eq!(
        of_kind(&sim, ForecastKind::ObjectiveRerollReady),
        [cooldown]
    );
    sim.apply(Command::TestGiveRobot {
        def: id("test:bot"),
    })
    .unwrap();
    let robot: RobotId = sim.state().robots().next().unwrap().id();
    assert_eq!(of_kind(&sim, ForecastKind::RobotReturned), []);
    sim.apply(Command::SendRobot { robot }).unwrap();
    let delay = of_kind(&sim, ForecastKind::RobotReturned)[0].0;
    // The forecast is exact.
    sim.advance(delay.checked_sub(Ms::from_millis(100)).unwrap());
    assert_eq!(of_kind(&sim, ForecastKind::RobotReturned).len(), 1);
    sim.advance(Ms::from_millis(100));
    assert_eq!(of_kind(&sim, ForecastKind::RobotReturned), []);
}
