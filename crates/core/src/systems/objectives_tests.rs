//! Tests of the counters and daily objectives (GAME_RULES § 12.4).

use crate::Command;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ItemId, ResidentId, RoomId, TeamId};
use crate::model::{ArrivalSource, ObjectiveSlot};
use crate::simulation::Simulation;
use crate::systems::{objectives, stats};
use crate::test_support::{fixture_sim, id, units};
use crate::units::{Milli, Ms};

const GENERATOR: RoomId = RoomId(9);

fn sim() -> Simulation {
    let mut sim = fixture_sim("test_minimal");
    sim.without_wanderers();
    // The objectives of the fixture wait for this population, so that other tests draw none.
    sim.state_mut().max_population_reached = 100;
    sim.apply(Command::BuildRoom {
        def: id("test:generator"),
        floor: 0,
        column: 4,
    })
    .unwrap();
    sim.drain_events();
    sim
}

/// The counters gained by `events` alone.
fn counted(events: &[SimEvent]) -> Vec<(String, u64)> {
    let mut sim = sim();
    sim.state_mut().stats.clear();
    let registry = sim.registry().clone();
    stats::count(sim.state_mut(), &registry, events);
    let stats = &sim.state().stats;
    stats
        .iter()
        .map(|(key, &value)| (key.as_str().to_owned(), value))
        .collect()
}

fn keys(expected: &[(&str, u64)]) -> Vec<(String, u64)> {
    let owned = expected.iter().map(|&(key, n)| (key.to_owned(), n));
    owned.collect()
}

#[test]
fn collections_rooms_and_incidents_are_counted() {
    let collected = SimEvent::ProductionCollected {
        room: GENERATOR,
        resource: id("test:food"),
        amount: Milli::from_millis(12_900),
        bonus: Milli::ZERO,
    };
    // In units, rounded down.
    assert_eq!(
        counted(&[collected]),
        keys(&[("collected", 12), ("collected:test:food", 12)])
    );
    let built = SimEvent::RoomBuilt { room: GENERATOR };
    assert_eq!(
        counted(&[built]),
        keys(&[("rooms_built", 1), ("rooms_built:test:generator", 1)])
    );
    let upgraded = SimEvent::RoomUpgraded {
        room: GENERATOR,
        level: 2,
    };
    assert_eq!(
        counted(&[upgraded]),
        keys(&[("rooms_upgraded", 1), ("rooms_upgraded:test:generator", 1)])
    );
    let resolved = SimEvent::IncidentResolved {
        room: GENERATOR,
        incident: id("test:fire"),
    };
    assert_eq!(
        counted(&[resolved]),
        keys(&[
            ("incidents_resolved", 1),
            ("incidents_resolved:test:fire", 1)
        ])
    );
}

#[test]
fn a_room_merged_at_once_still_counts_its_type() {
    // Room 40 was built and absorbed by the generator.
    let built = SimEvent::RoomBuilt { room: RoomId(40) };
    let merged = SimEvent::RoomMerged {
        room: GENERATOR,
        absorbed: RoomId(40),
    };
    assert_eq!(
        counted(&[built, merged]),
        keys(&[("rooms_built", 1), ("rooms_built:test:generator", 1)])
    );
}

#[test]
fn residents_are_counted() {
    let resident = ResidentId(3);
    let events = [
        SimEvent::RushSucceeded {
            room: GENERATOR,
            cells: units(20),
        },
        SimEvent::ResidentLeveledUp { resident, level: 2 },
        SimEvent::ResidentArrived {
            resident,
            source: ArrivalSource::Birth,
        },
        SimEvent::AptitudeTrained {
            resident,
            aptitude: id("test:vigor"),
            value: 4,
        },
        SimEvent::MedkitUsed {
            resident,
            healed: units(1),
        },
        SimEvent::ResidentRevived {
            resident,
            cost: units(1),
        },
    ];
    assert_eq!(
        counted(&events),
        keys(&[
            ("aptitude_points", 1),
            ("aptitude_points:test:vigor", 1),
            ("arrivals", 1),
            ("arrivals:birth", 1),
            ("level_ups", 1),
            ("medkits_used", 1),
            ("revives", 1),
            ("rushes_succeeded", 1),
        ])
    );
}

#[test]
fn crafts_fights_quests_and_crates_are_counted() {
    let resident = ResidentId(3);
    let team = TeamId(5);
    let events = [
        SimEvent::CraftCollected {
            room: GENERATOR,
            recipe: id("test:blade"),
            item: Some(ItemId(7)),
        },
        SimEvent::ItemScrapped {
            def: id("test:wire"),
            scrap: units(1),
            reason: crate::model::ScrapReason::Player,
        },
        SimEvent::ExplorationRoundPlayed {
            resident,
            victory: false,
        },
        SimEvent::ExplorationRoundPlayed {
            resident,
            victory: true,
        },
        SimEvent::CombatEnded {
            team,
            victory: true,
            enemies: 3,
        },
        SimEvent::CombatEnded {
            team,
            victory: false,
            enemies: 9,
        },
        SimEvent::QuestCompleted {
            team,
            quest: id("test:errand"),
        },
        SimEvent::CrateOpened {
            supply: id("test:box"),
            cards: Vec::new(),
        },
    ];
    assert_eq!(
        counted(&events),
        keys(&[
            ("crates_opened", 1),
            ("enemies_defeated", 4),
            ("explore_rounds", 2),
            ("items_crafted", 1),
            ("items_scrapped", 1),
            ("quests_completed", 1),
            ("quests_completed:test:errand", 1),
        ])
    );
}

#[test]
fn a_command_and_a_step_update_the_counters() {
    let mut sim = sim();
    assert_eq!(sim.state().stat("rooms_built"), 1);
    sim.apply(Command::StartExploration {
        resident: ResidentId(3),
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
    sim.advance(Ms::from_seconds(120));
    assert_eq!(sim.state().stat("explore_rounds"), 2);
}

#[test]
fn the_counters_advance_offline() {
    let mut sim = sim();
    sim.apply(Command::AssignResident {
        resident: ResidentId(3),
        room: Some(GENERATOR),
    })
    .unwrap();
    sim.apply(Command::StartExploration {
        resident: ResidentId(4),
        medkits: 0,
        antirads: 0,
    })
    .unwrap();
    sim.catch_up(Ms::from_seconds(600));
    assert_eq!(sim.state().stat("explore_rounds"), 10);
    assert!(sim.state().stat("collected:test:power") > 0);
}

fn drawn(sim: &Simulation) -> Vec<(String, u32)> {
    sim.state()
        .objectives()
        .iter()
        .map(|slot| {
            let id = slot.objective().map(ToString::to_string);
            (id.unwrap_or_default(), slot.target())
        })
        .collect()
}

#[test]
fn the_slots_are_filled_at_the_first_step_without_twice_the_same() {
    let mut sim = sim();
    assert_eq!(sim.state().objectives(), []);
    sim.advance(Ms::from_millis(100));
    let slots = drawn(&sim);
    assert_eq!(slots.len(), 2);
    let mut names: Vec<&str> = slots.iter().map(|(name, _)| name.as_str()).collect();
    names.sort_unstable();
    // The achievement is never drawn into a slot.
    assert_eq!(names, ["test:build", "test:gather"]);
    for (name, target) in &slots {
        let allowed: &[u32] = if name == "test:build" {
            &[1]
        } else {
            &[10, 20, 30]
        };
        assert!(allowed.contains(target), "{name} {target}");
    }
}

#[test]
fn every_step_of_the_range_is_drawn() {
    let mut seen = std::collections::BTreeSet::new();
    let mut sim = sim();
    let registry = sim.registry().clone();
    for seed in 0..60 {
        sim.state_mut().objectives = vec![ObjectiveSlot::default()];
        let mut rng = crate::rng::SimRng::from_seed(seed);
        objectives::draw(sim.state_mut(), &registry, &mut rng, 0);
        let slot = &sim.state().objectives()[0];
        if slot.objective() == Some(&id("test:gather")) {
            seen.insert(slot.target());
        }
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [10, 20, 30]);
}

/// Puts `objective` with `target` in the slot 0, counted from now.
fn hold(sim: &mut Simulation, objective: &str, stat: &str, target: u32) {
    let from = sim.state().stat(stat);
    sim.state_mut().objectives = vec![
        ObjectiveSlot {
            objective: Some(id(objective)),
            target,
            start: from,
            completed: false,
        },
        ObjectiveSlot::default(),
    ];
}

#[test]
fn a_reached_objective_is_announced_once_rewarded_and_drawn_again() {
    let mut sim = sim();
    hold(&mut sim, "test:gather", "collected:test:food", 10);
    let claim = Command::ClaimObjective { slot: 0 };
    let refused = sim.apply(claim.clone());
    let not_complete = CommandError::ObjectiveNotComplete { slot: 0 };
    assert_eq!(refused, Err(not_complete));
    let unknown = sim.apply(Command::ClaimObjective { slot: 2 });
    assert_eq!(unknown, Err(CommandError::UnknownSlot { slot: 2 }));
    let key = crate::model::StatKey::from_text("collected:test:food");
    sim.state_mut().stats.insert(key, 10);
    sim.drain_events();
    sim.advance(Ms::from_millis(200));
    let completed = SimEvent::ObjectiveCompleted { slot: 0 };
    let events = sim.drain_events();
    assert_eq!(events.iter().filter(|e| **e == completed).count(), 1);
    let cells = sim.state().stock(&id("test:cells"));
    sim.apply(claim).unwrap();
    assert_eq!(sim.state().stock(&id("test:cells")), cells + units(40));
    let claimed = SimEvent::ObjectiveClaimed {
        slot: 0,
        objective: id("test:gather"),
    };
    assert!(sim.drain_events().contains(&claimed));
    // Drawn again at once, counted from now.
    let slot = &sim.state().objectives()[0];
    assert!(slot.objective().is_some());
    let stat = match slot.objective().map(ToString::to_string).as_deref() {
        Some("test:gather") => 10,
        _ => 1,
    };
    assert_eq!(slot.start(), stat);
}

#[test]
fn a_new_objective_can_be_asked_once_per_cooldown() {
    let mut sim = sim();
    sim.advance(Ms::from_millis(100));
    let reroll = Command::RerollObjective { slot: 1 };
    let unknown = sim.apply(Command::RerollObjective { slot: 5 });
    assert_eq!(unknown, Err(CommandError::UnknownSlot { slot: 5 }));
    sim.apply(reroll.clone()).unwrap();
    let ready_at = Ms::from_millis(100 + 3_600_000);
    assert_eq!(sim.state().objective_reroll_ready_at(), ready_at);
    let refused = sim.apply(reroll.clone());
    assert_eq!(refused, Err(CommandError::RerollNotReady { ready_at }));
    sim.catch_up(Ms::from_seconds(3_600));
    sim.apply(reroll).unwrap();
}

#[test]
fn objectives_wait_for_their_population_and_season() {
    let mut sim = sim();
    let registry = sim.registry().clone();
    let mut rng = crate::rng::SimRng::from_seed(1);
    sim.state_mut().objectives = vec![ObjectiveSlot::default(); 2];
    let registry_mut = std::sync::Arc::make_mut(sim.registry_mut());
    for (name, population, season) in [
        ("test:build", 101, None),
        ("test:gather", 0, Some("test:winter")),
    ] {
        let def = registry_mut.objective_mut(&id(name)).unwrap();
        if let crate::data::defs::ObjectiveKind::Daily {
            min_population,
            season: in_season,
            ..
        } = &mut def.kind
        {
            *min_population = population;
            *in_season = season.map(id);
        }
    }
    let changed = sim.registry().clone();
    objectives::draw(sim.state_mut(), &changed, &mut rng, 0);
    assert_eq!(sim.state().objectives()[0].objective(), None);
    sim.state_mut().active_seasons.insert(id("test:winter"));
    objectives::draw(sim.state_mut(), &changed, &mut rng, 0);
    assert_eq!(
        sim.state().objectives()[0].objective(),
        Some(&id("test:gather"))
    );
    assert_eq!(registry.objectives().count(), 3);
}

#[test]
fn an_achievement_is_obtained_once_with_its_reward() {
    let mut sim = sim();
    let supply = id("test:box");
    // `builder` asks for 30 rooms; 28 are supposed built before, the generator included.
    let key = crate::model::StatKey::from_text("rooms_built");
    sim.state_mut().stats.insert(key, 28);
    for column in [7, 10] {
        sim.apply(Command::BuildRoom {
            def: id("test:kitchen"),
            floor: 0,
            column,
        })
        .unwrap();
    }
    assert_eq!(sim.state().stat("rooms_built"), 30);
    assert!(sim.state().achievements().is_empty());
    sim.drain_events();
    sim.advance(Ms::from_millis(100));
    let unlocked = SimEvent::AchievementUnlocked {
        achievement: id("test:builder"),
    };
    assert!(sim.drain_events().contains(&unlocked));
    assert_eq!(sim.state().crate_count(&supply), 1);
    sim.advance(Ms::from_seconds(1));
    assert!(!sim.drain_events().contains(&unlocked));
    assert_eq!(sim.state().crate_count(&supply), 1);
    assert_eq!(sim.state().achievements().len(), 1);
}

#[test]
fn an_achievement_reached_offline_is_obtained_during_the_catch_up() {
    let mut sim = sim();
    let key = crate::model::StatKey::from_text("rooms_built");
    sim.state_mut().stats.insert(key, 30);
    sim.catch_up(Ms::from_seconds(60));
    assert!(sim.state().achievements().contains(&id("test:builder")));
    assert_eq!(sim.state().crate_count(&id("test:box")), 1);
}
