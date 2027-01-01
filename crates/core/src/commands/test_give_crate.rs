//! `TestGiveCrate` (test only): the shelter receives a crate (GAME_RULES § 12.3).

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::model::CrateSource;
use crate::systems::{TickContext, crates};

/// Checks that the crate type exists.
pub(crate) fn validate(registry: &Registry, supply: &ContentId) -> Result<(), CommandError> {
    if registry.supply_crate(supply).is_none() {
        let supply = supply.clone();
        return Err(CommandError::UnknownCrate { supply });
    }
    Ok(())
}

/// Receives one.
pub(crate) fn execute(ctx: &mut TickContext<'_>, supply: &ContentId) {
    let source = CrateSource::Loot;
    crates::receive(ctx.state, ctx.registry, ctx.events, supply, 1, source);
}
