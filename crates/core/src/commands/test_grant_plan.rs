//! Test-only command: the shelter receives the plan of a recipe (GAME_RULES § 10.6). No
//! other source of plans exists before the exploration and the crates.

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::systems::{TickContext, crafting};

/// The recipe must exist.
pub(crate) fn validate(registry: &Registry, recipe: &ContentId) -> Result<(), CommandError> {
    if registry.recipe(recipe).is_none() {
        let recipe = recipe.clone();
        return Err(CommandError::UnknownRecipe { recipe });
    }
    Ok(())
}

/// Receives the plan, as loot would.
pub(crate) fn execute(ctx: &mut TickContext<'_>, recipe: &ContentId) {
    crafting::grant_plan(ctx.state, ctx.registry, ctx.events, recipe);
}
