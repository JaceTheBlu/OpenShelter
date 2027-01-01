use super::*;
use crate::data::defs::{LootEntry, LootKind};
use crate::simulation::Simulation;
use crate::test_support::{fixture_sim, id};

/// Brings a legendary resident in; returns whether somebody came.
fn bring(sim: &mut Simulation, legend: Option<&str>) -> bool {
    let registry = std::sync::Arc::clone(sim.registry_mut());
    let legend = legend.map(id);
    let mut rng = SimRng::from_seed(1);
    let mut events = Vec::new();
    let state = sim.state_mut();
    deliver(state, &registry, &mut rng, &mut events, legend.as_ref())
}

fn met(sim: &Simulation) -> Vec<String> {
    sim.state()
        .residents()
        .filter_map(|resident| resident.legend().map(ToString::to_string))
        .collect()
}

#[test]
fn a_legend_arrives_with_its_name_its_aptitudes_and_the_highest_rarity() {
    let mut sim = fixture_sim("test_minimal");
    assert!(bring(&mut sim, Some("test:ada")));
    let ada = sim
        .state()
        .residents()
        .find(|resident| resident.legend().is_some())
        .unwrap();
    assert_eq!((ada.first_name(), ada.last_name()), ("Ada", "Test"));
    assert!(ada.aptitudes.values().all(|&value| value == 10));
    assert_eq!(ada.aptitudes.len(), 7);
    assert_eq!(ada.rarity, Some(id("test:legendary")));
}

#[test]
fn a_legend_is_never_met_twice() {
    let mut sim = fixture_sim("test_minimal");
    assert!(bring(&mut sim, Some("test:ada")));
    assert!(!bring(&mut sim, Some("test:ada")));
    // The draw takes the one left, then an ordinary resident of the highest rarity.
    assert!(bring(&mut sim, None));
    assert_eq!(met(&sim), ["test:ada", "test:bo"]);
    // 8 residents for 8 places.
    assert_eq!(sim.state().population(), 8);
    assert!(!bring(&mut sim, None));
}

#[test]
fn without_a_legend_left_a_resident_of_the_highest_rarity_comes() {
    let mut sim = fixture_sim("test_minimal");
    sim.state_mut().legends_met = [id("test:ada"), id("test:bo")].into();
    let before = sim.state().population();
    assert!(bring(&mut sim, None));
    assert_eq!(sim.state().population(), before + 1);
    assert_eq!(met(&sim), [] as [&str; 0]);
}

#[test]
fn without_a_free_place_the_legend_can_be_found_again() {
    let mut sim = fixture_sim("test_minimal");
    assert!(bring(&mut sim, None));
    assert!(bring(&mut sim, None));
    sim.state_mut().legends_met.clear();
    assert!(!bring(&mut sim, Some("test:ada")));
    assert!(!sim.state().legends_met.contains(&id("test:ada")));
}

#[test]
fn the_cards_of_a_crate_name_different_legends() {
    let mut sim = fixture_sim("test_minimal");
    let table = std::sync::Arc::make_mut(sim.registry_mut())
        .loot_table_mut(&id("test:late"))
        .unwrap();
    table.rolls = 1;
    table.entries = vec![LootEntry {
        weight: 1,
        result: LootKind::Legend,
        rank: 2,
    }];
    let registry = std::sync::Arc::clone(sim.registry_mut());
    let mut rng = SimRng::from_seed(3);
    let mut cards = vec![vec![Loot::Legend { legend: None }]; 3];
    name_cards(sim.state(), &registry, &mut rng, &mut cards);
    let named: Vec<Option<ContentId>> = cards
        .into_iter()
        .flatten()
        .map(|found| match found {
            Loot::Legend { legend } => legend,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_ne!(named[0], named[1]);
    assert!(named[0].is_some() && named[1].is_some());
    assert_eq!(named[2], None);
    let found = crate::systems::loot::roll(&registry, &mut rng, &id("test:late"), 0);
    assert_eq!(found, [Loot::Legend { legend: None }]);
}
