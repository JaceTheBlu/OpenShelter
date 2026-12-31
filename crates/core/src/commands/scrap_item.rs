//! `ScrapItem`: the player recycles a stored item (GAME_RULES § 10.4).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ItemId;
use crate::model::ScrapReason;
use crate::state::GameState;
use crate::systems::{TickContext, inventory};
use crate::units::Milli;

/// Checks, in this order (§ 10.9): the item, not equipped.
pub(crate) fn validate(state: &GameState, item: ItemId) -> Result<(), CommandError> {
    if state.item(item).is_none() {
        return Err(CommandError::UnknownItem { item });
    }
    if state.is_equipped(item) {
        return Err(CommandError::ItemInUse { item });
    }
    Ok(())
}

/// Destroys the item and stores its scrap; what does not fit is lost.
pub(crate) fn execute(ctx: &mut TickContext<'_>, item: ItemId) {
    let Some(instance) = ctx.state.items.remove(&item) else {
        return;
    };
    let value = ctx
        .registry
        .item(&instance.def)
        .map_or(Milli::ZERO, |def| def.scrap_value);
    let scrap = inventory::add_scrap(ctx.state, ctx.registry, value);
    ctx.events.push(SimEvent::ItemScrapped {
        def: instance.def,
        scrap,
        reason: ScrapReason::Player,
    });
    if scrap < value
        && let Some(rules) = &ctx.registry.rules().equipment
    {
        let resource = rules.scrap_resource.clone();
        ctx.events.push(SimEvent::StorageFull { resource });
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ItemId, ResidentId};
    use crate::model::ScrapReason;
    use crate::queries;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    /// New game holding one blade (item 9).
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_equipment");
        sim.apply(Command::TestGiveItem {
            def: id("test:blade"),
        })
        .unwrap();
        sim.drain_events();
        sim
    }

    const BLADE: ItemId = ItemId(9);

    fn scrapped(amount: i64) -> SimEvent {
        SimEvent::ItemScrapped {
            def: id("test:blade"),
            scrap: units(amount),
            reason: ScrapReason::Player,
        }
    }

    #[test]
    fn a_stored_item_becomes_scrap() {
        let mut sim = sim();
        sim.apply(Command::ScrapItem { item: BLADE }).unwrap();
        // scrap_value of the blade: 14.
        assert_eq!(sim.drain_events(), [scrapped(14)]);
        assert_eq!(sim.state().stock(&id("test:scrap")), units(14));
        assert_eq!(queries::inventory(sim.state()).len(), 0);
        assert_eq!(
            sim.apply(Command::ScrapItem { item: BLADE }),
            Err(CommandError::UnknownItem { item: BLADE })
        );
    }

    #[test]
    fn the_scrap_is_capped() {
        let mut sim = sim();
        sim.apply(Command::TestAdjustStock {
            resource: id("test:scrap"),
            amount: units(190),
        })
        .unwrap();
        sim.drain_events();
        sim.apply(Command::ScrapItem { item: BLADE }).unwrap();
        // Capacity 200: 10 of the 14 fit.
        assert_eq!(
            sim.drain_events(),
            [
                scrapped(10),
                SimEvent::StorageFull {
                    resource: id("test:scrap")
                }
            ]
        );
        assert_eq!(sim.state().stock(&id("test:scrap")), units(200));
    }

    #[test]
    fn an_equipped_item_is_not_recycled() {
        let mut sim = sim();
        sim.apply(Command::EquipItem {
            resident: ResidentId(3),
            item: BLADE,
        })
        .unwrap();
        let before = sim.state().hash();
        let refused = sim.apply(Command::ScrapItem { item: BLADE });
        assert_eq!(refused, Err(CommandError::ItemInUse { item: BLADE }));
        assert_eq!(sim.state().hash(), before);
    }
}
