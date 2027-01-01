//! Test-only command: draws a loot table and delivers the result (GAME_RULES § 11.2),
//! without fortune.

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::model::{ItemSource, LootBag};
use crate::systems::{TickContext, loot};

/// The table must exist.
pub(crate) fn validate(registry: &Registry, table: &ContentId) -> Result<(), CommandError> {
    if registry.loot_table(table).is_none() {
        let table = table.clone();
        return Err(CommandError::UnknownLootTable { table });
    }
    Ok(())
}

/// Draws the table and brings the loot in.
pub(crate) fn execute(ctx: &mut TickContext<'_>, table: &ContentId) {
    let mut bag = LootBag::default();
    for found in loot::roll(ctx.registry, ctx.rng, table, 0) {
        bag.add(found);
    }
    let source = ItemSource::Loot;
    let _stored = loot::deliver(ctx.state, ctx.registry, ctx.rng, ctx.events, &bag, source);
}
