//! `ClaimObjective`: takes the reward of a reached objective, and draws another one
//! (GAME_RULES § 12.4).

use crate::data::Registry;
use crate::data::defs::RewardDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::model::{CrateSource, ItemSource, LootBag, ObjectiveSlot};
use crate::state::GameState;
use crate::systems::{TickContext, crates, loot, modes, objectives};
use crate::units::Milli;

/// The slot `index` of the rules, if there is one.
pub(super) fn slot_exists(registry: &Registry, slot: u32) -> Result<usize, CommandError> {
    let slots = registry.rules().objectives.map_or(0, |rules| rules.slots);
    if slot >= slots {
        return Err(CommandError::UnknownSlot { slot });
    }
    usize::try_from(slot).map_err(|_| CommandError::UnknownSlot { slot })
}

/// Checks, in this order: the slot, its target reached.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    slot: u32,
) -> Result<(), CommandError> {
    let index = slot_exists(registry, slot)?;
    let reached = state
        .objectives
        .get(index)
        .is_some_and(|held| objectives::is_complete(state, registry, held));
    if !reached {
        return Err(CommandError::ObjectiveNotComplete { slot });
    }
    Ok(())
}

/// Gives the reward, then draws the slot again.
pub(crate) fn execute(ctx: &mut TickContext<'_>, slot: u32) {
    let registry = ctx.registry;
    let Some(objective) = objectives::objective_of(ctx.state, slot) else {
        return;
    };
    let Some(def) = registry.objective(&objective) else {
        return;
    };
    ctx.events
        .push(SimEvent::ObjectiveClaimed { slot, objective });
    give(ctx, &def.reward, CrateSource::Objective);
    let index = usize::try_from(slot).unwrap_or(usize::MAX);
    if let Some(held) = ctx.state.objectives.get_mut(index) {
        *held = ObjectiveSlot::default();
    }
    objectives::draw(ctx.state, registry, ctx.rng, index);
}

/// Gives a reward: its resources (multiplied by the reward of the mode, up to the
/// capacity), its crates, then its loot table.
pub(crate) fn give(ctx: &mut TickContext<'_>, reward: &RewardDef, source: CrateSource) {
    let registry = ctx.registry;
    let multiplier = modes::of(ctx.state, registry).reward;
    for (resource, &amount) in &reward.resources {
        let _stored: Milli = ctx.state.store(resource, amount.scale_bp(multiplier));
    }
    for (supply, &count) in &reward.crates {
        crates::receive(ctx.state, registry, ctx.events, supply, count, source);
    }
    if let Some(table) = &reward.loot {
        let mut bag = LootBag::default();
        for found in loot::roll(registry, ctx.rng, table, 0) {
            bag.add(found);
        }
        let from = ItemSource::Loot;
        let _stored = loot::deliver(ctx.state, registry, ctx.rng, ctx.events, &bag, from);
    }
}
