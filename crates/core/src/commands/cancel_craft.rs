//! `CancelCraft`: a workshop gives up its craft and gets everything back (GAME_RULES § 10.5).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::state::GameState;
use crate::systems::{TickContext, inventory};

/// Checks, in this order (§ 10.9): the room, a craft.
pub(crate) fn validate(state: &GameState, room: RoomId) -> Result<(), CommandError> {
    if state.room(room).is_none() {
        return Err(CommandError::UnknownRoom { room });
    }
    if state.craft(room).is_none() {
        return Err(CommandError::NoCraft { room });
    }
    Ok(())
}

/// Gives back the cost (up to the capacities) and the ingredients.
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId) {
    let Some(craft) = ctx.state.crafts.remove(&room) else {
        return;
    };
    if let Some(recipe) = ctx.registry.recipe(&craft.recipe) {
        for (resource, &amount) in &recipe.cost {
            ctx.state.store(resource, amount);
        }
        for ingredient in &recipe.ingredients {
            for _ in 0..ingredient.count {
                inventory::give_back(ctx.state, ingredient.item.clone());
            }
        }
    }
    let recipe = craft.recipe;
    ctx.events.push(SimEvent::CraftCancelled { room, recipe });
}
