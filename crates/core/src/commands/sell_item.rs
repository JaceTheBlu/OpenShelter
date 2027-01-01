//! `SellItem`: the player sells a stored item for currency (GAME_RULES § 13.1).

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ItemId;
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// Checks, in this order: the item, not equipped, its rarity has a sale value.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    item: ItemId,
) -> Result<(), CommandError> {
    let Some(instance) = state.item(item) else {
        return Err(CommandError::UnknownItem { item });
    };
    if state.is_equipped(item) {
        return Err(CommandError::ItemInUse { item });
    }
    if queries::sell_value(registry, &instance.def) == Milli::ZERO {
        return Err(CommandError::ItemNotSellable { item });
    }
    Ok(())
}

/// Removes the item and adds its sale value to the currency (which has no cap).
pub(crate) fn execute(ctx: &mut TickContext<'_>, item: ItemId) {
    let Some(instance) = ctx.state.items.remove(&item) else {
        return;
    };
    let cells = queries::sell_value(ctx.registry, &instance.def);
    ctx.state.earn(ctx.registry, cells);
    ctx.events.push(SimEvent::ItemSold {
        def: instance.def,
        cells,
    });
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ItemId, ResidentId};
    use crate::queries;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    /// New game holding one blade (item 9), a rare item: sold 30.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TestGiveItem {
            def: id("test:blade"),
        })
        .unwrap();
        sim.drain_events();
        sim
    }

    const BLADE: ItemId = ItemId(9);

    #[test]
    fn a_stored_item_is_sold_for_its_rarity() {
        let mut sim = sim();
        let before = sim.state().stock(&id("test:cells"));
        sim.apply(Command::SellItem { item: BLADE }).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ItemSold {
                def: id("test:blade"),
                cells: units(30)
            }]
        );
        assert_eq!(sim.state().stock(&id("test:cells")), before + units(30));
        assert_eq!(queries::inventory(sim.state()).len(), 0);
        let error = sim.apply(Command::SellItem { item: BLADE }).unwrap_err();
        assert_eq!(error, CommandError::UnknownItem { item: BLADE });
    }

    #[test]
    fn an_equipped_item_is_not_sold() {
        let mut sim = sim();
        sim.apply(Command::EquipItem {
            resident: ResidentId(3),
            item: BLADE,
        })
        .unwrap();
        let before = sim.state().hash();
        let refused = sim.apply(Command::SellItem { item: BLADE });
        assert_eq!(refused, Err(CommandError::ItemInUse { item: BLADE }));
        assert_eq!(sim.state().hash(), before);
    }

    #[test]
    fn an_item_of_a_rarity_without_value_is_not_sold() {
        let registry = crate::test_support::fixture_registry("test_minimal");
        let value = queries::sell_value(&registry, &id("test:unknown"));
        assert_eq!(value, crate::units::Milli::ZERO);
        let error = CommandError::ItemNotSellable { item: BLADE };
        assert_eq!(error.code(), "item_not_sellable");
    }
}
