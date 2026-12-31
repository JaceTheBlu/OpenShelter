//! `StartCraft`: a workshop starts a recipe (GAME_RULES § 10.5).

use crate::data::Registry;
use crate::data::defs::RecipeDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, ItemId, RoomId};
use crate::model::Craft;
use crate::state::GameState;
use crate::systems::{TickContext, crafting};
use crate::units::Ms;

/// Checks, in this order (§ 10.9): the room, a workshop, the recipe, its kind, the rank of
/// its result, its plan, no craft, no incident, the cost, the ingredients.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    recipe: &ContentId,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    let Some(workshop) = registry
        .room(instance.def())
        .and_then(|def| def.crafting.as_ref())
    else {
        return Err(CommandError::NotAWorkshop { room });
    };
    let Some(def) = registry.recipe(recipe) else {
        let recipe = recipe.clone();
        return Err(CommandError::UnknownRecipe { recipe });
    };
    let recipe = def.id.clone();
    if !workshop.kinds.contains(&def.kind) {
        return Err(CommandError::RecipeNotAllowed { room, recipe });
    }
    let max_rank = workshop.max_rank.get(instance.level()).copied();
    if rank_of(registry, def) > max_rank {
        return Err(CommandError::RarityTooHigh { room, recipe });
    }
    if !crafting::is_known(state, def) {
        return Err(CommandError::PlanUnknown { recipe });
    }
    if state.craft(room).is_some() {
        return Err(CommandError::CraftInProgress { room });
    }
    if state.has_incident(room) {
        return Err(CommandError::IncidentInProgress { room });
    }
    check_cost(state, registry, def)?;
    check_ingredients(state, def)
}

/// Rank of the rarity of the result of `recipe`.
fn rank_of(registry: &Registry, recipe: &RecipeDef) -> Option<u32> {
    let rarity = match registry.theme(&recipe.result) {
        Some(theme) if !crafting::makes_an_item(recipe) => &theme.rarity,
        _ => &registry.item(&recipe.result)?.rarity,
    };
    Some(registry.rarity(rarity)?.rank)
}

fn check_cost(
    state: &GameState,
    registry: &Registry,
    recipe: &RecipeDef,
) -> Result<(), CommandError> {
    for (resource, &needed) in &recipe.cost {
        let available = state.stock(resource);
        if available >= needed {
            continue;
        }
        return Err(if *resource == registry.rules().currency {
            CommandError::NotEnoughCurrency { needed, available }
        } else {
            CommandError::NotEnoughResource {
                resource: resource.clone(),
                needed,
                available,
            }
        });
    }
    Ok(())
}

fn check_ingredients(state: &GameState, recipe: &RecipeDef) -> Result<(), CommandError> {
    for ingredient in &recipe.ingredients {
        let available = stored_of(state, &ingredient.item).count();
        let available = u32::try_from(available).unwrap_or(u32::MAX);
        if available < ingredient.count {
            return Err(CommandError::MissingIngredients {
                item: ingredient.item.clone(),
                needed: ingredient.count,
                available,
            });
        }
    }
    Ok(())
}

/// Stored items of type `def`, smallest identifiers first.
fn stored_of<'a>(state: &'a GameState, def: &'a ContentId) -> impl Iterator<Item = ItemId> {
    state
        .stored_items()
        .filter(move |item| item.def() == def)
        .map(crate::model::Item::id)
}

/// Pays the cost, takes the ingredients and starts the craft.
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId, recipe: &ContentId) {
    let Some(def) = ctx.registry.recipe(recipe) else {
        return;
    };
    for (resource, &amount) in &def.cost {
        ctx.state.take(resource, amount);
    }
    for ingredient in &def.ingredients {
        let count = usize::try_from(ingredient.count).unwrap_or(usize::MAX);
        let used: Vec<ItemId> = stored_of(ctx.state, &ingredient.item).take(count).collect();
        for item in used {
            ctx.state.items.remove(&item);
        }
    }
    let craft = Craft {
        recipe: def.id.clone(),
        elapsed: Ms::ZERO,
        cycle: Ms::ZERO,
    };
    ctx.state.crafts.insert(room, craft);
    let recipe = def.id.clone();
    ctx.events.push(SimEvent::CraftStarted { room, recipe });
}
