//! Crates (GAME_RULES § 12.3): receiving and opening them. No `tick`.

use crate::data::Registry;
use crate::data::defs::CrateDef;
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::model::{CrateSource, Loot, LootBag};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::{TickContext, legends, loot};

/// Adds `count` crates of type `def`. Does nothing for an unknown type or a count of 0.
pub(crate) fn receive(
    state: &mut GameState,
    registry: &Registry,
    events: &mut Vec<SimEvent>,
    def: &ContentId,
    count: u32,
    source: CrateSource,
) {
    let Some(supply) = registry.supply_crate(def) else {
        return;
    };
    if count == 0 {
        return;
    }
    let held = state.crates.entry(supply.id.clone()).or_insert(0);
    *held = held.saturating_add(count);
    events.push(SimEvent::CrateReceived {
        supply: supply.id.clone(),
        count,
        source,
    });
}

/// The cards of one opening: `cards` draws of the table with no fortune, the last one drawn
/// again in the guarantee table if no card reaches its rank.
fn draw(registry: &Registry, rng: &mut SimRng, supply: &CrateDef) -> Vec<Vec<Loot>> {
    let mut cards: Vec<Vec<Loot>> = (0..supply.cards)
        .map(|_| loot::roll(registry, rng, &supply.table, 0))
        .collect();
    if let Some(guarantee) = &supply.guaranteed {
        let reached = cards
            .iter()
            .flatten()
            .any(|found| loot::rank_of_found(registry, found) >= guarantee.min_rank);
        if let (false, Some(last)) = (reached, cards.last_mut()) {
            *last = loot::roll(registry, rng, &guarantee.table, 0);
        }
    }
    cards
}

/// Opens one crate of type `def`: every card is drawn first, then their results are given
/// in order.
pub(crate) fn open(ctx: &mut TickContext<'_>, def: &ContentId) {
    let registry = ctx.registry;
    let Some(supply) = registry.supply_crate(def) else {
        return;
    };
    let Some(held) = ctx.state.crates.get_mut(def) else {
        return;
    };
    *held = held.saturating_sub(1);
    if *held == 0 {
        ctx.state.crates.remove(def);
    }
    let mut cards = draw(registry, ctx.rng, supply);
    legends::name_cards(ctx.state, registry, ctx.rng, &mut cards);
    ctx.events.push(SimEvent::CrateOpened {
        supply: supply.id.clone(),
        cards: cards.clone(),
    });
    let mut bag = LootBag::default();
    for found in cards.into_iter().flatten() {
        bag.add(found);
    }
    let source = crate::model::ItemSource::Crate;
    let _stored = loot::deliver(ctx.state, registry, ctx.rng, ctx.events, &bag, source);
}

#[cfg(test)]
#[path = "crates_tests.rs"]
mod tests;
