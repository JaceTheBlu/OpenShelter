//! Daily objectives and achievements (GAME_RULES § 12.4), slot 12 of the step.

use crate::commands::claim_objective;
use crate::data::Registry;
use crate::data::defs::{ObjectiveDef, ObjectiveKind};
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::model::{CrateSource, ObjectiveSlot};
use crate::rng::SimRng;
use crate::state::GameState;
use crate::systems::{TickContext, stats};

/// Progress of a slot: what its counter gained since the draw.
pub(crate) fn progress(state: &GameState, registry: &Registry, slot: &ObjectiveSlot) -> u64 {
    slot.objective
        .as_ref()
        .and_then(|id| registry.objective(id))
        .map_or(0, |def| {
            state.stat(def.stat.as_str()).saturating_sub(slot.start)
        })
}

/// True once the slot reached its target.
pub(crate) fn is_complete(state: &GameState, registry: &Registry, slot: &ObjectiveSlot) -> bool {
    slot.objective.is_some() && progress(state, registry, slot) >= u64::from(slot.target)
}

/// True if `def` may be drawn into the slot `index`.
fn is_available(state: &GameState, def: &ObjectiveDef, index: usize) -> bool {
    let ObjectiveKind::Daily {
        min_population,
        ref season,
        weight,
        ..
    } = def.kind
    else {
        return false;
    };
    let in_season = season
        .as_ref()
        .is_none_or(|season| state.active_seasons.contains(season));
    let elsewhere = state
        .objectives
        .iter()
        .enumerate()
        .any(|(other, slot)| other != index && slot.objective.as_ref() == Some(&def.id));
    weight > 0 && in_season && min_population <= state.max_population_reached && !elsewhere
}

/// Draws the objective and the target of the slot `index`; leaves it empty if nothing is
/// available.
pub(crate) fn draw(state: &mut GameState, registry: &Registry, rng: &mut SimRng, index: usize) {
    let available: Vec<&ObjectiveDef> = registry
        .objectives()
        .filter(|def| is_available(state, def, index))
        .collect();
    let weights: Vec<u32> = available
        .iter()
        .map(|def| match def.kind {
            ObjectiveKind::Daily { weight, .. } => weight,
            ObjectiveKind::Achievement { .. } => 0,
        })
        .collect();
    let chosen = rng
        .pick_weighted(&weights)
        .and_then(|i| available.get(i).copied());
    let slot = match chosen {
        Some(def) => filled(state, rng, def),
        None => ObjectiveSlot::default(),
    };
    if let Some(held) = state.objectives.get_mut(index) {
        *held = slot;
    }
}

/// A slot holding `def`, its target drawn on the steps of its range.
fn filled(state: &GameState, rng: &mut SimRng, def: &ObjectiveDef) -> ObjectiveSlot {
    let ObjectiveKind::Daily {
        target_min,
        target_max,
        step,
        ..
    } = def.kind
    else {
        return ObjectiveSlot::default();
    };
    let steps = (target_max - target_min) / step.max(1);
    let drawn = rng.range(0, i64::from(steps) + 1);
    let target = target_min + step * u32::try_from(drawn).unwrap_or(0);
    ObjectiveSlot {
        objective: Some(def.id.clone()),
        target,
        start: state.stat(def.stat.as_str()),
        completed: false,
    }
}

/// Fills the empty slots and announces the ones that reached their target.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let Some(rules) = &registry.rules().objectives else {
        return;
    };
    let slots = usize::try_from(rules.slots).unwrap_or(0);
    if ctx.state.objectives.len() < slots {
        ctx.state
            .objectives
            .resize_with(slots, ObjectiveSlot::default);
    }
    for index in 0..slots {
        let Some(slot) = ctx.state.objectives.get(index) else {
            continue;
        };
        if slot.objective.is_none() {
            draw(ctx.state, registry, ctx.rng, index);
        } else if !slot.completed && is_complete(ctx.state, registry, slot) {
            if let Some(slot) = ctx.state.objectives.get_mut(index) {
                slot.completed = true;
            }
            let slot = u32::try_from(index).unwrap_or(u32::MAX);
            ctx.events.push(SimEvent::ObjectiveCompleted { slot });
        }
    }
}

/// Obtains every achievement whose counter reached its target, once, with its reward. What
/// the rewards bring is counted too.
pub(crate) fn achievements(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let first = ctx.events.len();
    let reached: Vec<&ObjectiveDef> = registry
        .objectives()
        .filter(|def| match def.kind {
            // The counter first: most are far from their target.
            ObjectiveKind::Achievement { target } => {
                ctx.state.stat(def.stat.as_str()) >= u64::from(target)
                    && !ctx.state.achievements.contains(&def.id)
            }
            ObjectiveKind::Daily { .. } => false,
        })
        .collect();
    for def in reached {
        ctx.state.achievements.insert(def.id.clone());
        ctx.events.push(SimEvent::AchievementUnlocked {
            achievement: def.id.clone(),
        });
        claim_objective::give(ctx, &def.reward, CrateSource::Achievement);
    }
    let events = ctx.events.get(first..).unwrap_or_default();
    if events.is_empty() {
        return;
    }
    stats::count(ctx.state, registry, events);
}

/// Identifier of the objective of the slot `index`.
pub(crate) fn objective_of(state: &GameState, index: u32) -> Option<ContentId> {
    let index = usize::try_from(index).ok()?;
    state.objectives.get(index)?.objective.clone()
}

#[cfg(test)]
#[path = "objectives_tests.rs"]
mod tests;
