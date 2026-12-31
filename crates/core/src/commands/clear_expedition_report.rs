//! `ClearExpeditionReport`: erases the report of a finished exploration (GAME_RULES § 11.4).

use crate::error::CommandError;
use crate::ids::ResidentId;
use crate::model::{Expedition, ExpeditionPhase};
use crate::state::GameState;
use crate::systems::TickContext;

/// The exploration of the resident is over.
pub(crate) fn validate(state: &GameState, resident: ResidentId) -> Result<(), CommandError> {
    match state.expedition(resident).map(Expedition::phase) {
        Some(ExpeditionPhase::Returned) => Ok(()),
        _ => Err(CommandError::NoReport { resident }),
    }
}

/// Erases it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    ctx.state.expeditions.remove(&resident);
}
