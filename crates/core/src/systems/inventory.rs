//! The inventory (GAME_RULES § 10.2): receiving items, giving them back.
//!
//! Not a system of the tick: the commands and the systems that bring items call it.

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, ItemId};
use crate::model::{Item, ItemSource, ScrapReason};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::pets;
use crate::units::Milli;

/// Receives a new item of type `def`: stored if a place is free, turned into scrap
/// otherwise. Does nothing for an unknown item type.
pub(crate) fn receive(
    state: &mut GameState,
    registry: &Registry,
    rng: &mut SimRng,
    events: &mut Vec<SimEvent>,
    def: &ContentId,
    source: ItemSource,
) {
    let Some(item) = registry.item(def) else {
        return;
    };
    let def = item.id.clone();
    if state.is_inventory_full() {
        let scrap = add_scrap(state, registry, item.scrap_value);
        events.push(SimEvent::ItemScrapped {
            def,
            scrap,
            reason: ScrapReason::InventoryFull,
        });
    } else {
        let item = give_back(state, def.clone());
        let bonus = pets::draw(registry, rng, &def);
        if let Some(instance) = state.items.get_mut(&item) {
            instance.bonus = bonus;
        }
        events.push(SimEvent::ItemReceived { item, def, source });
    }
}

/// Puts an item of type `def` in the inventory, even above the capacity: what the player
/// already owned comes back.
pub(crate) fn give_back(state: &mut GameState, def: ContentId) -> ItemId {
    let id = ItemId(state.next_id());
    state.items.insert(
        id,
        Item {
            id,
            def,
            bonus: None,
        },
    );
    id
}

/// Adds `amount` of scrap, up to the capacity; returns what was added.
pub(crate) fn add_scrap(state: &mut GameState, registry: &Registry, amount: Milli) -> Milli {
    match &registry.rules().equipment {
        Some(rules) => state.store(&rules.scrap_resource, amount),
        None => Milli::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::ids::{ItemId, RoomId};
    use crate::model::{ItemSource, ScrapReason};
    use crate::queries;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_registry, fixture_sim, id, units};

    fn give(sim: &mut Simulation, def: &str) -> Vec<SimEvent> {
        sim.drain_events();
        sim.apply(Command::TestGiveItem { def: id(def) }).unwrap();
        sim.drain_events()
    }

    fn build_storage(sim: &mut Simulation, column: u8) -> RoomId {
        sim.drain_events();
        sim.apply(Command::BuildRoom {
            def: id("test:storage"),
            floor: 0,
            column,
        })
        .unwrap();
        match sim.drain_events().first() {
            Some(SimEvent::RoomBuilt { room }) => *room,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn capacity_follows_the_storage_rooms() {
        let mut sim = fixture_sim("test_minimal");
        // inventory_base_capacity 4.
        assert_eq!(queries::inventory_capacity(sim.state()), 4);
        sim.state_mut().max_population_reached = 10;
        // inventory_bonus [10, 14, 18] per module: 4 + 10 = 14, then 4 + 14 = 18.
        let first = build_storage(&mut sim, 4);
        assert_eq!(queries::inventory_capacity(sim.state()), 14);
        sim.apply(Command::UpgradeRoom { room: first }).unwrap();
        assert_eq!(queries::inventory_capacity(sim.state()), 18);
        sim.apply(Command::DestroyRoom { room: first }).unwrap();
        assert_eq!(queries::inventory_capacity(sim.state()), 4);
        // Two level 1 rooms merge: 4 + 2 × 10 = 24.
        sim.apply(Command::TestAdjustStock {
            resource: id("test:cells"),
            amount: units(1_000),
        })
        .unwrap();
        let left = build_storage(&mut sim, 4);
        build_storage(&mut sim, 7);
        assert_eq!(sim.state().room(left).map(|r| r.modules), Some(2));
        assert_eq!(queries::inventory_capacity(sim.state()), 24);
    }

    #[test]
    fn a_received_item_is_stored_with_a_new_identifier() {
        let mut sim = fixture_sim("test_minimal");
        let next = sim.state().next_id;
        let events = give(&mut sim, "test:blade");
        let item = ItemId(next);
        assert_eq!(
            events,
            [SimEvent::ItemReceived {
                item,
                def: id("test:blade"),
                source: ItemSource::Loot
            }]
        );
        let stored = queries::inventory(sim.state());
        assert_eq!(stored.len(), 1);
        assert_eq!((stored[0].id(), stored[0].def()), (item, &id("test:blade")));
        assert_eq!(sim.state().item(item), Some(stored[0]));
    }

    #[test]
    fn a_full_inventory_turns_the_item_into_scrap() {
        let mut sim = fixture_sim("test_minimal");
        for _ in 0..4 {
            give(&mut sim, "test:wire");
        }
        // scrap_value of the blade: 14.
        assert_eq!(
            give(&mut sim, "test:blade"),
            [SimEvent::ItemScrapped {
                def: id("test:blade"),
                scrap: units(14),
                reason: ScrapReason::InventoryFull
            }]
        );
        assert_eq!(queries::inventory(sim.state()).len(), 4);
        assert_eq!(sim.state().stock(&id("test:scrap")), units(14));
        // The scrap stock is capped at 200: 195 + 14 keeps 5 more.
        sim.apply(Command::TestAdjustStock {
            resource: id("test:scrap"),
            amount: units(181),
        })
        .unwrap();
        assert_eq!(
            give(&mut sim, "test:blade"),
            [SimEvent::ItemScrapped {
                def: id("test:blade"),
                scrap: units(5),
                reason: ScrapReason::InventoryFull
            }]
        );
        assert_eq!(sim.state().stock(&id("test:scrap")), units(200));
    }

    #[test]
    fn what_is_given_back_goes_above_the_capacity() {
        let mut sim = fixture_sim("test_minimal");
        for _ in 0..4 {
            give(&mut sim, "test:wire");
        }
        super::give_back(sim.state_mut(), id("test:gear"));
        assert_eq!(queries::inventory(sim.state()).len(), 5);
        assert!(matches!(
            give(&mut sim, "test:wire")[..],
            [SimEvent::ItemScrapped { .. }]
        ));
    }

    #[test]
    fn an_unknown_item_type_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim
            .apply(Command::TestGiveItem {
                def: id("test:nothing"),
            })
            .unwrap_err();
        assert_eq!(error.code(), "unknown_item");
    }

    #[test]
    fn a_loaded_game_keeps_its_items_and_capacity() {
        let mut sim = fixture_sim("test_minimal");
        give(&mut sim, "test:blade");
        let registry = fixture_registry("test_minimal");
        let loaded = Simulation::from_save(registry, sim.to_save()).unwrap();
        assert_eq!(loaded.state(), sim.state());
    }
}
