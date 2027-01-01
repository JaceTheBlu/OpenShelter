//! Tests of the game modes (GAME_RULES § 12.5).

use std::sync::Arc;

use super::{chance, of, revivable};
use crate::Command;
use crate::data::defs::Modifiers;
use crate::error::{CommandError, DataErrorKind};
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::queries;
use crate::simulation::{NewGameOptions, Simulation};
use crate::systems::{consumption, health};
use crate::test_support::{FIXTURE_SEED, fixture_registry, fixture_sim, id, units};
use crate::units::{Bp, Milli};

fn game(mode: Option<&str>) -> Simulation {
    let options = NewGameOptions {
        mode: mode.map(id),
        name: None,
    };
    let registry = fixture_registry("test_minimal");
    Simulation::new_game(registry, FIXTURE_SEED, options).unwrap()
}

fn hard() -> Simulation {
    game(Some("test:hard"))
}

#[test]
fn the_mode_is_chosen_at_the_start_and_saved() {
    let default = game(None);
    assert_eq!(default.state().mode(), None);
    assert_eq!(of(default.state(), default.registry()), Modifiers::NEUTRAL);
    let sim = hard();
    assert_eq!(sim.state().mode(), Some(&id("test:hard")));
    let registry = fixture_registry("test_minimal");
    let loaded = Simulation::from_save(Arc::clone(&registry), sim.to_save()).unwrap();
    assert_eq!(loaded.state().mode(), Some(&id("test:hard")));
    let unknown = NewGameOptions {
        mode: Some(ContentId::parse("test:easy").unwrap()),
        name: None,
    };
    let refused = Simulation::new_game(registry, 1, unknown).unwrap_err();
    let expected = DataErrorKind::UnknownReference {
        kind: "mode",
        id: "test:easy".to_owned(),
    };
    assert_eq!(refused.kind, expected);
}

#[test]
fn a_new_game_without_option_is_unchanged() {
    assert_eq!(
        game(None).state().hash(),
        fixture_sim("test_minimal").state().hash()
    );
}

#[test]
fn the_chances_are_multiplied_and_bounded() {
    // 0.15 × 1.5 = 2 250 Bp.
    assert_eq!(
        chance(Bp::from_bp(1_500), Bp::from_bp(15_000)),
        Bp::from_bp(2_250)
    );
    assert_eq!(chance(Bp::from_bp(9_000), Bp::from_bp(15_000)), Bp::ONE);
    assert_eq!(chance(Bp::from_bp(1_500), Bp::ONE), Bp::from_bp(1_500));
}

#[test]
fn a_fallen_resident_is_gone_for_good_without_revival() {
    for (mut sim, fallen) in [(game(None), 1), (hard(), 0)] {
        assert_eq!(revivable(sim.state(), sim.registry()), fallen == 1);
        let resident = ResidentId(3);
        sim.state_mut().residents.get_mut(&resident).unwrap().health = Milli::ZERO;
        sim.run_system(health::remove_dead);
        assert!(sim.state().resident(resident).is_none());
        assert_eq!(sim.state().fallen().count(), fallen);
    }
    let refused = hard().apply(Command::ReviveResident {
        resident: ResidentId(3),
    });
    assert_eq!(refused, Err(CommandError::ReviveDisabled));
}

#[test]
fn the_residents_eat_and_drink_more() {
    let spent = |mut sim: Simulation| {
        let food = sim.registry().rules().food_resource.clone();
        let before = sim.state().stock(&food);
        for _ in 0..600 {
            sim.state_mut().time += crate::constants::TICK;
            sim.run_system(consumption::tick);
        }
        (before - sim.state().stock(&food)).as_millis()
    };
    let normal = spent(game(None));
    // Over one minute, the share of × 1.25 of the hourly food, rounded as one total.
    let harsh = spent(hard());
    assert!(normal > 0);
    assert!((harsh - normal * 5 / 4).abs() <= 1, "{harsh} {normal}");
}

#[test]
fn a_rush_is_riskier() {
    let generator = RoomId(9);
    let risk = |mut sim: Simulation| {
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        queries::rush_fail_chance(sim.state(), sim.registry(), generator)
            .unwrap()
            .as_bp()
    };
    assert_eq!(risk(hard()), risk(game(None)) + 1_000);
}

#[test]
fn the_accelerator_can_be_forbidden() {
    let mut sim = game(None);
    sim.state_mut().mode = Some(id("test:hard"));
    let registry = Arc::make_mut(sim.registry_mut());
    registry.modifiers_mut(&id("test:hard")).accelerator_allowed = false;
    let command = Command::UseAccelerator {
        target: crate::AcceleratorTarget::Craft(RoomId(9)),
    };
    assert_eq!(sim.apply(command), Err(CommandError::AcceleratorDisabled));
}

#[test]
fn the_rewards_are_multiplied() {
    let mut sim = hard();
    let registry = sim.registry().clone();
    let def = registry.objective(&id("test:gather")).unwrap();
    let cells = id("test:cells");
    let before = sim.state().stock(&cells);
    let mut ctx = sim.context();
    crate::commands::claim_objective::give(
        &mut ctx,
        &def.reward,
        crate::model::CrateSource::Objective,
    );
    // 40 cells × 1.5.
    assert_eq!(sim.state().stock(&cells), before + units(60));
}
