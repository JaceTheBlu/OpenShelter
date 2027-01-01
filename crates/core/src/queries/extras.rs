//! Queries of the phase 5 screens (GAME_RULES § 12): objectives, achievements, robots, door
//! and mode. They only read the state and apply the checks of the commands.

use std::collections::BTreeMap;

use crate::commands::{place_robot, recall_robot, repair_robot, reroll_objective, send_robot};
use crate::data::Registry;
use crate::data::defs::{ObjectiveKind, RoomCategory};
use crate::error::CommandError;
use crate::ids::{ContentId, RobotId};
use crate::model::{RobotPhase, RobotPlace};
use crate::state::GameState;
use crate::systems::{modes, objectives};
use crate::units::{Milli, Ms};

/// A slot of daily objective as shown to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectiveStatus {
    /// The slot, from 0.
    pub slot: u32,
    /// The objective drawn; `None` for an empty slot.
    pub objective: Option<ContentId>,
    /// What the counter gained since the draw, at most the target.
    pub progress: u64,
    /// Target drawn.
    pub target: u32,
    /// True once the reward can be claimed.
    pub complete: bool,
    /// Resources its reward gives in this mode, see [`reward_resources`].
    pub reward: BTreeMap<ContentId, Milli>,
}

/// Resources the reward of objective or achievement `id` gives in this game: the amounts of
/// its definition times the reward of the mode (the capacity of the stocks is not applied).
/// Empty for an unknown objective.
#[must_use]
pub fn reward_resources(
    state: &GameState,
    registry: &Registry,
    id: &ContentId,
) -> BTreeMap<ContentId, Milli> {
    let multiplier = modes::of(state, registry).reward;
    registry.objective(id).map_or_else(BTreeMap::new, |def| {
        def.reward
            .resources
            .iter()
            .map(|(resource, amount)| (resource.clone(), amount.scale_bp(multiplier)))
            .collect()
    })
}

/// The slots of the rules, in order; a slot not yet filled is empty.
#[must_use]
pub fn objective_statuses(state: &GameState, registry: &Registry) -> Vec<ObjectiveStatus> {
    let slots = registry.rules().objectives.map_or(0, |rules| rules.slots);
    (0..slots)
        .map(|slot| {
            let held = usize::try_from(slot)
                .ok()
                .and_then(|index| state.objectives().get(index));
            let objective = held.and_then(|held| held.objective().cloned());
            let target = held.map_or(0, crate::model::ObjectiveSlot::target);
            ObjectiveStatus {
                slot,
                progress: held.map_or(0, |held| {
                    objectives::progress(state, registry, held).min(u64::from(target))
                }),
                complete: held.is_some_and(|held| objectives::is_complete(state, registry, held)),
                reward: objective
                    .as_ref()
                    .map_or_else(BTreeMap::new, |id| reward_resources(state, registry, id)),
                objective,
                target,
            }
        })
        .collect()
}

/// Game time before a slot can be drawn again (GAME_RULES § 12.4); zero when it can.
#[must_use]
pub fn reroll_delay(state: &GameState, registry: &Registry) -> Ms {
    match reroll_objective::validate(state, registry, 0) {
        Err(CommandError::RerollNotReady { ready_at }) => {
            ready_at.checked_sub(state.time()).unwrap_or(Ms::ZERO)
        }
        _ => Ms::ZERO,
    }
}

/// An achievement as shown to the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AchievementStatus {
    /// The achievement.
    pub id: ContentId,
    /// Value of its counter, at most the target.
    pub progress: u64,
    /// Target.
    pub target: u32,
    /// True once obtained.
    pub obtained: bool,
    /// Resources its reward gives in this mode.
    pub reward: BTreeMap<ContentId, Milli>,
}

/// Every achievement of the content, in identifier order.
#[must_use]
pub fn achievement_statuses(state: &GameState, registry: &Registry) -> Vec<AchievementStatus> {
    registry
        .objectives()
        .filter_map(|def| {
            let ObjectiveKind::Achievement { target } = def.kind else {
                return None;
            };
            let obtained = state.achievements().contains(&def.id);
            let counter = state.stat(def.stat.as_str()).min(u64::from(target));
            Some(AchievementStatus {
                id: def.id.clone(),
                progress: if obtained { u64::from(target) } else { counter },
                target,
                obtained,
                reward: reward_resources(state, registry, &def.id),
            })
        })
        .collect()
}

/// What can be done with a robot now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RobotStatus {
    /// Full health of its type.
    pub max_health: Milli,
    /// Price of a repair.
    pub repair_cost: Milli,
    /// True if robots of its type explore.
    pub explores: bool,
    /// Floors where `PlaceRobot` is accepted.
    pub floors: Vec<u8>,
    /// Refusal `PlaceRobot` would answer to store it.
    pub store: Option<CommandError>,
    /// Refusal of `SendRobot`.
    pub send: Option<CommandError>,
    /// Refusal of `RecallRobot`.
    pub recall: Option<CommandError>,
    /// Refusal of `RepairRobot`.
    pub repair: Option<CommandError>,
    /// Time before an exploring robot is home if nothing is done; for an outbound robot,
    /// the time before it turns back by itself.
    pub returns_in: Option<Ms>,
}

/// What can be done with `robot`; `None` for an unknown robot.
#[must_use]
pub fn robot_status(state: &GameState, registry: &Registry, robot: RobotId) -> Option<RobotStatus> {
    let instance = state.robot(robot)?;
    let def = registry.robot(instance.def())?;
    let returns_in = match instance.place() {
        RobotPlace::Exploring { started, phase, .. } => {
            let at = match phase {
                RobotPhase::Returning { arrives_at } => Some(arrives_at),
                RobotPhase::Outbound => def.explore.map(|explore| started + explore.max_time),
            };
            at.map(|at| at.checked_sub(state.time()).unwrap_or(Ms::ZERO))
        }
        RobotPlace::Idle | RobotPlace::Floor { .. } | RobotPlace::Broken => None,
    };
    Some(RobotStatus {
        max_health: def.health,
        repair_cost: def.repair_cost,
        explores: def.explore.is_some(),
        floors: (0..state.grid().floors())
            .filter(|floor| place_robot::validate(state, robot, Some(*floor)).is_ok())
            .collect(),
        store: place_robot::validate(state, robot, None).err(),
        send: send_robot::validate(state, registry, robot).err(),
        recall: recall_robot::validate(state, robot).err(),
        repair: repair_robot::validate(state, registry, robot).err(),
        returns_in,
    })
}

/// Health of the door after the next upgrade of the entrance; `None` without a door or at
/// the last level.
#[must_use]
pub fn door_next_health(state: &GameState, registry: &Registry) -> Option<Milli> {
    state.rooms().find_map(|room| {
        let def = registry.room(room.def())?;
        if def.category != RoomCategory::Entrance {
            return None;
        }
        def.door
            .as_ref()?
            .get(room.level().checked_add(1)?)
            .copied()
    })
}

/// The mode of the game: the chosen one, else the default one; `None` without modes.
#[must_use]
pub fn current_mode<'a>(state: &'a GameState, registry: &'a Registry) -> Option<&'a ContentId> {
    state
        .mode()
        .or_else(|| registry.modes().map(|modes| &modes.default))
}

#[cfg(test)]
#[path = "extras_tests.rs"]
mod tests;
