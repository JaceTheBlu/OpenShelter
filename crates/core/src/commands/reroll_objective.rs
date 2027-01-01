//! `RerollObjective`: draws another objective in a slot, once per cooldown
//! (GAME_RULES § 12.4).

use crate::commands::claim_objective::slot_exists;
use crate::data::Registry;
use crate::error::CommandError;
use crate::state::GameState;
use crate::systems::{TickContext, objectives};

/// Checks, in this order: the slot, the cooldown over.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    slot: u32,
) -> Result<(), CommandError> {
    slot_exists(registry, slot)?;
    let ready_at = state.objective_reroll_ready_at;
    if state.time < ready_at {
        return Err(CommandError::RerollNotReady { ready_at });
    }
    Ok(())
}

/// Draws the slot and starts the cooldown.
pub(crate) fn execute(ctx: &mut TickContext<'_>, slot: u32) {
    let registry = ctx.registry;
    let Some(rules) = registry.rules().objectives else {
        return;
    };
    let index = usize::try_from(slot).unwrap_or(usize::MAX);
    if ctx.state.objectives.len() <= index {
        let slots = usize::try_from(rules.slots).unwrap_or(0);
        ctx.state.objectives.resize_with(slots, Default::default);
    }
    objectives::draw(ctx.state, registry, ctx.rng, index);
    ctx.state.objective_reroll_ready_at = ctx.state.time + rules.reroll_cooldown;
}
