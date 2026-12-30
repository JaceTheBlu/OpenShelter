//! Limits every stock to its storage capacity (GAME_RULES § 2.2).
//!
//! A stock can be above its capacity after a storage room is destroyed, downgraded by a
//! merge or changed directly: the excess is lost.

use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::systems::TickContext;
use crate::units::Milli;

/// Brings every stock above its capacity back to the capacity, and reports it.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let over: Vec<(ContentId, Milli)> = ctx
        .state
        .stocks()
        .filter_map(|(resource, stock)| {
            let capacity = ctx.state.storage_capacity(resource)?;
            (stock > capacity).then(|| (resource.clone(), capacity))
        })
        .collect();
    for (resource, capacity) in over {
        ctx.state.stocks.insert(resource.clone(), capacity);
        ctx.events.push(SimEvent::StorageFull { resource });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{fixture_sim, id, units};

    #[test]
    fn stock_above_capacity_is_clamped_and_reported() {
        let mut sim = fixture_sim("test_minimal");
        // Capacity of food: 100; the currency is unlimited.
        sim.state_mut().stocks.insert(id("test:food"), units(150));
        sim.state_mut()
            .stocks
            .insert(id("test:cells"), units(5_000));
        sim.run_system(tick);
        assert_eq!(sim.state().stock(&id("test:food")), units(100));
        assert_eq!(sim.state().stock(&id("test:cells")), units(5_000));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::StorageFull {
                resource: id("test:food")
            }]
        );
        // At the capacity: nothing more.
        sim.run_system(tick);
        assert_eq!(sim.drain_events(), []);
    }
}
