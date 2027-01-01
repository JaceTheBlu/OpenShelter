//! Tests of the crates (GAME_RULES § 12.3): receiving, opening, guarantee and draws.

use crate::Command;
use crate::data::Registry;
use crate::data::defs::{Guarantee, LootKind};
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::model::{ArrivalSource, CrateSource, Loot};
use crate::rng::SimRng;
use crate::simulation::Simulation;
use crate::systems::crates::draw;
use crate::systems::loot;
use crate::test_support::{FIXTURE_SEED, fixture_registry, fixture_sim, id, units};

fn give(sim: &mut Simulation, supply: &str) {
    let supply = id(supply);
    sim.apply(Command::TestGiveCrate { supply }).unwrap();
    sim.drain_events();
}

fn open(sim: &mut Simulation, supply: &str) -> Vec<SimEvent> {
    let supply = id(supply);
    sim.apply(Command::OpenCrate { supply }).unwrap();
    sim.drain_events()
}

fn ranks(registry: &Registry, cards: &[Vec<Loot>]) -> Vec<u32> {
    let rank = |found| loot::rank_of_found(registry, found);
    cards.iter().flatten().map(rank).collect()
}

#[test]
fn crates_are_counted_by_type_and_taken_one_by_one() {
    let mut sim = fixture_sim("test_minimal");
    let missing = id("test:nothing");
    let refused = sim.apply(Command::OpenCrate {
        supply: missing.clone(),
    });
    assert_eq!(refused, Err(CommandError::UnknownCrate { supply: missing }));
    let supply = id("test:box");
    let refused = sim.apply(Command::OpenCrate {
        supply: supply.clone(),
    });
    let none = CommandError::NoCrate {
        supply: supply.clone(),
    };
    assert_eq!(refused, Err(none));
    sim.apply(Command::TestGiveCrate {
        supply: supply.clone(),
    })
    .unwrap();
    let received = SimEvent::CrateReceived {
        supply: supply.clone(),
        count: 1,
        source: CrateSource::Loot,
    };
    assert_eq!(sim.drain_events(), [received]);
    give(&mut sim, "test:box");
    assert_eq!(sim.state().crate_count(&supply), 2);
    open(&mut sim, "test:box");
    open(&mut sim, "test:box");
    // Only crates found inside may remain.
    assert_eq!(sim.state().crate_count(&supply), 0);
}

#[test]
fn the_last_card_is_drawn_again_when_no_card_reaches_the_rank() {
    let registry = fixture_registry("test_minimal");
    let mut supply = registry.supply_crate(&id("test:box")).unwrap().clone();
    // The junk table has nothing of rank 2. The guarantee table gives the blade.
    supply.table = id("test:junk");
    supply.guaranteed = Some(Guarantee {
        min_rank: 2,
        table: id("test:box_rare"),
    });
    let mut rng = SimRng::from_seed(FIXTURE_SEED);
    let cards = draw(&registry, &mut rng, &supply);
    assert_eq!(cards.len(), 3);
    let blade = Loot::Item {
        item: id("test:blade"),
    };
    assert_eq!(cards[2], [blade]);
    assert!(ranks(&registry, &cards[..2]).iter().all(|&rank| rank < 2));
}

#[test]
fn the_draws_are_the_cards_then_the_guarantee() {
    let registry = fixture_registry("test_minimal");
    let supply = registry.supply_crate(&id("test:box")).unwrap();
    for seed in 0..50 {
        let mut rng = SimRng::from_seed(seed);
        let mut replay = SimRng::from_seed(seed);
        let cards = draw(&registry, &mut rng, supply);
        let mut expected: Vec<Vec<Loot>> = (0..3)
            .map(|_| loot::roll(&registry, &mut replay, &supply.table, 0))
            .collect();
        if ranks(&registry, &expected).iter().all(|&rank| rank == 0) {
            let table = id("test:box_rare");
            expected[2] = loot::roll(&registry, &mut replay, &table, 0);
        }
        assert_eq!(cards, expected);
        assert_eq!(rng, replay);
        assert!(ranks(&registry, &cards).iter().any(|&rank| rank >= 1));
    }
    let table = registry.loot_table(&id("test:box")).unwrap();
    assert!(matches!(table.entries[2].result, LootKind::Resident { .. }));
}

/// A crate whose single card is the entry `index` of the table `box`.
fn open_entry(sim: &mut Simulation, index: usize) -> Vec<SimEvent> {
    let registry = std::sync::Arc::make_mut(sim.registry_mut());
    let table = registry.loot_table_mut(&id("test:box")).unwrap();
    table.entries = vec![table.entries[index].clone()];
    let supply = registry.crate_mut(&id("test:box")).unwrap();
    (supply.cards, supply.guaranteed) = (1, None);
    give(sim, "test:box");
    open(sim, "test:box")
}

#[test]
fn a_resident_arrives_or_counts_for_currency_without_place() {
    let mut sim = fixture_sim("test_minimal");
    // Population 6, capacity 8.
    let events = open_entry(&mut sim, 2);
    let arrived = events.iter().any(|event| {
        matches!(
            event,
            SimEvent::ResidentArrived {
                source: ArrivalSource::Crate,
                ..
            }
        )
    });
    assert!(arrived, "{events:?}");
    assert_eq!(sim.state().population(), 7);
    let mut full = fixture_sim("test_minimal");
    let cells = full.state().stock(&id("test:cells"));
    full.state_mut().cache.population_capacity = 6;
    open_entry(&mut full, 2);
    assert_eq!(full.state().population(), 6);
    assert_eq!(full.state().stock(&id("test:cells")), cells + units(30));
}

#[test]
fn a_robot_above_the_limit_counts_for_currency() {
    let mut sim = fixture_sim("test_minimal");
    for _ in 0..2 {
        sim.apply(Command::TestGiveRobot {
            def: id("test:bot"),
        })
        .unwrap();
    }
    let cells = sim.state().stock(&id("test:cells"));
    open_entry(&mut sim, 3);
    assert_eq!(sim.state().robots().count(), 2);
    assert_eq!(sim.state().stock(&id("test:cells")), cells + units(50));
}

#[test]
fn a_crate_inside_a_crate_is_added_unopened() {
    let mut sim = fixture_sim("test_minimal");
    let events = open_entry(&mut sim, 4);
    assert_eq!(sim.state().crate_count(&id("test:kennel")), 1);
    let received = SimEvent::CrateReceived {
        supply: id("test:kennel"),
        count: 1,
        source: CrateSource::Loot,
    };
    assert!(events.contains(&received), "{events:?}");
    // The kennel holds a pet: received with its value.
    open(&mut sim, "test:kennel");
    let pet = sim.state().items.values().next().unwrap();
    assert_eq!(pet.def(), &id("test:hound"));
    assert!(pet.bonus().is_some());
}
