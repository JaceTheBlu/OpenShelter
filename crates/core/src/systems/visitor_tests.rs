//! Tests of the rare visitor (GAME_RULES § 12.6).

use super::{average_fortune, chance};
use crate::Command;
use crate::data::defs::VisitorRulesDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId};
use crate::model::{IncidentOrigin, Visitor};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id, units};
use crate::units::{Bp, Milli, Ms};

const GENERATOR: RoomId = RoomId(9);

/// Rules that always bring a visitor, which stays 8 s and carries 100 cells.
fn rules() -> VisitorRulesDef {
    VisitorRulesDef {
        check_interval: Ms::from_seconds(60),
        chance_base: Bp::ONE,
        chance_per_fortune: Bp::from_bp(0),
        stay: Ms::from_seconds(8),
        cells_min: 100,
        cells_max: 100,
        cells_fortune_weight: 5,
        crate_chance: Bp::ONE,
        supply: Some(id("test:box")),
    }
}

/// A generator with one resident; the grace is over at 1 s.
fn sim() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    let all = sim.rules_mut();
    all.visitor = Some(rules());
    all.incident_grace = Ms::from_seconds(1);
    all.incident_chance = Bp::ZERO;
    all.raid_chance = Bp::ZERO;
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim.apply(Command::AssignResident {
        resident: ResidentId(3),
        room: Some(GENERATOR),
    })
    .unwrap();
    sim.drain_events();
    sim
}

#[test]
fn the_chance_grows_with_the_average_fortune() {
    let mut visiting = rules();
    visiting.chance_base = Bp::from_bp(200);
    visiting.chance_per_fortune = Bp::from_bp(20);
    // 2 % + 7 × 0.2 % = 340 Bp.
    assert_eq!(chance(&visiting, 7), Bp::from_bp(340));
    assert_eq!(chance(&visiting, 1_000_000), Bp::ONE);
}

#[test]
fn a_visitor_comes_at_the_check_and_leaves_at_its_deadline() {
    let mut sim = sim();
    sim.advance(Ms::from_millis(59_900));
    assert_eq!(sim.state().visitor(), None);
    sim.advance(Ms::from_millis(100));
    let expected = Visitor {
        room: GENERATOR,
        leaves_at: Ms::from_seconds(68),
    };
    assert_eq!(sim.state().visitor(), Some(expected));
    let appeared = SimEvent::VisitorAppeared { room: GENERATOR };
    assert!(sim.drain_events().contains(&appeared));
    sim.advance(Ms::from_millis(7_900));
    assert!(sim.state().visitor().is_some());
    sim.advance(Ms::from_millis(100));
    assert_eq!(sim.state().visitor(), None);
    assert!(sim.drain_events().contains(&SimEvent::VisitorLeft));
}

#[test]
fn nobody_comes_offline_during_the_grace_or_a_raid() {
    let mut offline = sim();
    offline.catch_up(Ms::from_seconds(600));
    assert_eq!(offline.state().visitor(), None);
    let mut grace = sim();
    grace.rules_mut().incident_grace = Ms::from_seconds(60);
    grace.advance(Ms::from_seconds(60));
    assert_eq!(grace.state().visitor(), None);
    let mut raided = sim();
    let entrance = raided.state().rooms().next().unwrap().id();
    let raiders = id("test:raiders");
    let mut ctx = raided.context();
    crate::systems::incidents::start(&mut ctx, entrance, &raiders, IncidentOrigin::Raid);
    raided.state_mut().time = Ms::from_millis(59_900);
    raided.run_system(|ctx| {
        ctx.state.time = Ms::from_seconds(60);
        super::tick(ctx);
    });
    assert_eq!(raided.state().visitor(), None);
}

#[test]
fn a_present_visitor_keeps_the_others_away() {
    let mut sim = sim();
    sim.rules_mut().visitor.as_mut().unwrap().stay = Ms::from_seconds(90);
    sim.advance(Ms::from_seconds(120));
    assert_eq!(
        sim.state().visitor().map(|v| v.leaves_at()),
        Some(Ms::from_seconds(150))
    );
}

#[test]
fn catching_gives_currency_and_maybe_a_crate() {
    let mut sim = sim();
    let catch = Command::CatchVisitor { room: GENERATOR };
    assert_eq!(sim.apply(catch.clone()), Err(CommandError::NoVisitor));
    sim.advance(Ms::from_seconds(60));
    let elsewhere = RoomId(1);
    let wrong = sim.apply(Command::CatchVisitor { room: elsewhere });
    assert_eq!(wrong, Err(CommandError::WrongRoom { room: elsewhere }));
    let fortune = average_fortune(sim.state(), sim.registry());
    let cells = id("test:cells");
    let before = sim.state().stock(&cells);
    sim.drain_events();
    sim.apply(catch.clone()).unwrap();
    // 100 × (100 + fortune × 5) / 100.
    let won = units(100 + i64::try_from(fortune).unwrap() * 5);
    assert!(won > Milli::ZERO);
    assert_eq!(sim.state().stock(&cells), before + won);
    let caught = SimEvent::VisitorCaught {
        cells: won,
        supply: Some(id("test:box")),
    };
    assert_eq!(sim.drain_events()[0], caught);
    assert_eq!(sim.state().crate_count(&id("test:box")), 1);
    assert_eq!(sim.state().stat("visitors_caught"), 1);
    assert_eq!(sim.apply(catch), Err(CommandError::NoVisitor));
}

#[test]
fn the_mode_and_the_season_multiply_the_currency() {
    let mut sim = sim();
    sim.rules_mut().fortune_aptitude = None;
    sim.state_mut().mode = Some(id("test:hard"));
    sim.state_mut().active_seasons.insert(id("test:winter"));
    sim.state_mut().visitor = Some(Visitor {
        room: GENERATOR,
        leaves_at: Ms::from_seconds(5),
    });
    let cells = id("test:cells");
    let before = sim.state().stock(&cells);
    sim.apply(Command::CatchVisitor { room: GENERATOR })
        .unwrap();
    // 100 × 1.5 (mode) × 2 (season).
    assert_eq!(sim.state().stock(&cells), before + units(300));
}

#[test]
fn the_visitor_follows_a_merge_and_leaves_a_destroyed_room() {
    let mut sim = sim();
    sim.advance(Ms::from_seconds(60));
    let mut ctx = sim.context();
    super::room_gone(&mut ctx, GENERATOR, Some(RoomId(1)));
    assert_eq!(sim.state().visitor().map(|v| v.room()), Some(RoomId(1)));
    sim.drain_events();
    let mut ctx = sim.context();
    super::room_gone(&mut ctx, RoomId(1), None);
    assert_eq!(sim.state().visitor(), None);
    assert_eq!(sim.drain_events(), [SimEvent::VisitorLeft]);
}
