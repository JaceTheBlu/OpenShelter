//! Crafts of the workshops (GAME_RULES § 10.5), and the plans of the recipes (§ 10.6).
//!
//! A craft advances like a production cycle: paused without resident, in a disabled room or
//! by an incident that blocks the production, and kept in proportion when its duration
//! changes. Once over, it waits for `Collect` (`commands/collect.rs`), offline too.

use crate::data::Registry;
use crate::data::defs::{CraftKind, RecipeDef};
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::state::GameState;
use crate::systems::{TickContext, inventory, production};
use crate::units::{Milli, Ms};

/// Advances every craft that is not ready by one step.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if ctx.state.crafts.is_empty() {
        return;
    }
    let rooms: Vec<RoomId> = ctx.state.crafts.keys().copied().collect();
    for room in rooms {
        let Some(cycle) = running_duration(ctx.state, ctx.registry, room) else {
            continue;
        };
        let Some(craft) = ctx.state.crafts.get_mut(&room) else {
            continue;
        };
        let elapsed = production::rescale(craft.elapsed, craft.cycle, cycle) + ctx.step;
        craft.cycle = cycle;
        craft.elapsed = elapsed.min(cycle);
        if craft.is_ready() {
            ctx.events.push(SimEvent::CraftReady { room });
        }
    }
}

/// Duration of the craft of `room` with its current residents, if it advances now: not
/// ready, not paused.
fn running_duration(state: &GameState, registry: &Registry, room: RoomId) -> Option<Ms> {
    let craft = state.craft(room).filter(|craft| !craft.is_ready())?;
    let instance = state.room(room)?;
    if production::pause(state, registry, instance).is_some() {
        return None;
    }
    duration(state, registry, room, registry.recipe(craft.recipe())?)
}

/// Duration of `recipe` made in `room` by its current residents; `None` if the room is not
/// a workshop.
pub(crate) fn duration(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    recipe: &RecipeDef,
) -> Option<Ms> {
    let instance = state.room(room)?;
    let crafting = registry.room(instance.def())?.crafting.as_ref()?;
    production::crew_duration(
        state,
        registry,
        instance,
        recipe.base_time,
        crafting.aptitude_weight,
    )
}

/// Receives the plan of `recipe` (GAME_RULES § 10.6): learned if unknown, turned into
/// `plan_duplicate_scrap` scrap otherwise. Does nothing for an unknown recipe.
#[allow(dead_code)] // Plans come from loot and crates (phases 4 and 5).
pub(crate) fn grant_plan(
    state: &mut GameState,
    registry: &Registry,
    events: &mut Vec<SimEvent>,
    recipe: &ContentId,
) {
    let Some(def) = registry.recipe(recipe) else {
        return;
    };
    let recipe = def.id.clone();
    if is_known(state, def) {
        let rules = registry.rules().equipment.as_ref();
        let amount = rules.map_or(Milli::ZERO, |rules| rules.plan_duplicate_scrap);
        let scrap = inventory::add_scrap(state, registry, amount);
        events.push(SimEvent::PlanDuplicated { recipe, scrap });
    } else {
        state.known_plans.insert(recipe.clone());
        events.push(SimEvent::PlanLearned { recipe });
    }
}

/// True if the plan of `recipe` is not needed or known.
pub(crate) fn is_known(state: &GameState, recipe: &RecipeDef) -> bool {
    !recipe.requires_plan || state.known_plans.contains(&recipe.id)
}

/// True if collecting `recipe` puts an item in the inventory.
pub(crate) fn makes_an_item(recipe: &RecipeDef) -> bool {
    recipe.kind != CraftKind::Theme
}
