//! Test-only command: the shelter receives an item (GAME_RULES § 10.2).

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::model::ItemSource;
use crate::systems::{TickContext, inventory};

/// The item type must exist.
pub(crate) fn validate(registry: &Registry, def: &ContentId) -> Result<(), CommandError> {
    if registry.item(def).is_none() {
        let item = def.clone();
        return Err(CommandError::UnknownItemType { item });
    }
    Ok(())
}

/// Receives the item, as loot would.
pub(crate) fn execute(ctx: &mut TickContext<'_>, def: &ContentId) {
    inventory::receive(
        ctx.state,
        ctx.registry,
        ctx.rng,
        ctx.events,
        def,
        ItemSource::Loot,
    );
}
