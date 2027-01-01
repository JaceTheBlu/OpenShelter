//! `OpenCrate`: opens one crate of a type (GAME_RULES § 12.3).

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::state::GameState;
use crate::systems::{TickContext, crates};

/// Checks, in this order: the crate type exists, the shelter has one.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    supply: &ContentId,
) -> Result<(), CommandError> {
    if registry.supply_crate(supply).is_none() {
        let supply = supply.clone();
        return Err(CommandError::UnknownCrate { supply });
    }
    if state.crate_count(supply) == 0 {
        let supply = supply.clone();
        return Err(CommandError::NoCrate { supply });
    }
    Ok(())
}

/// Opens it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, supply: &ContentId) {
    crates::open(ctx, supply);
}
