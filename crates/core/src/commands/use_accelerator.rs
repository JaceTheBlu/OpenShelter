//! `UseAccelerator`: ends a wait at once (GAME_RULES § 11.9).

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, RoomId, TeamId};
use crate::model::{ExpeditionPhase, QuestPhase};
use crate::state::GameState;
use crate::systems::{TickContext, crafting, modes, production};
use crate::units::{Milli, Ms};

/// What an accelerator is used on (`{"expedition": 3}`, `{"team": 9}`, `{"craft": 7}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AcceleratorTarget {
    /// The way back of the expedition of this resident.
    Expedition(ResidentId),
    /// The way or the walk of this quest team.
    Team(TeamId),
    /// The craft of this room.
    Craft(RoomId),
}

/// Time left before the end of the wait of `target`.
fn remaining(
    state: &GameState,
    registry: &Registry,
    target: AcceleratorTarget,
) -> Result<Option<Ms>, CommandError> {
    let now = state.time;
    let left = |deadline: Ms| deadline.checked_sub(now);
    Ok(match target {
        AcceleratorTarget::Expedition(resident) => {
            let expedition = state
                .expedition(resident)
                .ok_or(CommandError::UnknownTarget)?;
            match expedition.phase() {
                ExpeditionPhase::Returning { arrives_at } => left(arrives_at),
                _ => None,
            }
        }
        AcceleratorTarget::Team(team) => {
            let team = state.quest_team(team).ok_or(CommandError::UnknownTarget)?;
            match *team.phase() {
                QuestPhase::Outbound { arrives_at } | QuestPhase::Returning { arrives_at, .. } => {
                    left(arrives_at)
                }
                QuestPhase::Walking { until, .. } => left(until),
                QuestPhase::Dialogue { .. } | QuestPhase::Combat(_) => None,
            }
        }
        AcceleratorTarget::Craft(room) => {
            if state.room(room).is_none() {
                return Err(CommandError::UnknownTarget);
            }
            // Only a craft that advances: a paused one has no time left to speak of.
            let cycle = crafting::running_duration(state, registry, room);
            cycle.zip(state.craft(room)).and_then(|(cycle, craft)| {
                cycle.checked_sub(production::rescale(craft.elapsed, craft.cycle, cycle))
            })
        }
    })
}

/// Units to spend: one for each started `seconds_per_unit`, at least one.
pub(crate) fn cost(
    state: &GameState,
    registry: &Registry,
    target: AcceleratorTarget,
) -> Result<u32, CommandError> {
    let left = remaining(state, registry, target)?;
    let rules = registry
        .rules()
        .accelerator
        .as_ref()
        .ok_or(CommandError::AcceleratorDisabled)?;
    let left = left
        .filter(|&left| left > Ms::ZERO)
        .ok_or(CommandError::NothingToAccelerate)?;
    let units = left.as_millis().div_ceil(rules.per_unit.as_millis().max(1));
    Ok(u32::try_from(units).unwrap_or(u32::MAX))
}

/// The target can be accelerated and the stock covers the cost.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    target: AcceleratorTarget,
) -> Result<(), CommandError> {
    if !modes::of(state, registry).accelerator_allowed {
        return Err(CommandError::AcceleratorDisabled);
    }
    let cost = cost(state, registry, target)?;
    let Some(rules) = &registry.rules().accelerator else {
        return Err(CommandError::AcceleratorDisabled);
    };
    let needed = Milli::from_units(cost.into());
    let available = state.stock(&rules.resource);
    if available < needed {
        return Err(CommandError::NotEnoughResource {
            resource: rules.resource.clone(),
            needed,
            available,
        });
    }
    Ok(())
}

/// Spends the units; the deadline becomes now, processed at the next step.
pub(crate) fn execute(ctx: &mut TickContext<'_>, target: AcceleratorTarget) {
    let registry = ctx.registry;
    let (Ok(cost), Some(rules)) = (
        cost(ctx.state, registry, target),
        &registry.rules().accelerator,
    ) else {
        return;
    };
    ctx.state
        .take(&rules.resource, Milli::from_units(cost.into()));
    let now = ctx.state.time;
    ctx.events.push(SimEvent::AcceleratorUsed { cost });
    match target {
        AcceleratorTarget::Expedition(resident) => {
            if let Some(expedition) = ctx.state.expeditions.get_mut(&resident) {
                expedition.phase = ExpeditionPhase::Returning { arrives_at: now };
            }
        }
        AcceleratorTarget::Team(team) => {
            if let Some(team) = ctx.state.quest_teams.get_mut(&team) {
                match &mut team.phase {
                    QuestPhase::Outbound { arrives_at }
                    | QuestPhase::Returning { arrives_at, .. } => *arrives_at = now,
                    QuestPhase::Walking { until, .. } => *until = now,
                    QuestPhase::Dialogue { .. } | QuestPhase::Combat(_) => {}
                }
            }
        }
        AcceleratorTarget::Craft(room) => {
            let cycle = crafting::running_duration(ctx.state, registry, room);
            if let (Some(cycle), Some(craft)) = (cycle, ctx.state.crafts.get_mut(&room)) {
                craft.cycle = cycle;
                craft.elapsed = cycle;
                ctx.events.push(SimEvent::CraftReady { room });
            }
        }
    }
}

#[cfg(test)]
#[path = "use_accelerator_tests.rs"]
mod tests;
