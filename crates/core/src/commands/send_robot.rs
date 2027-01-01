//! `SendRobot`: a robot leaves to gather currency (GAME_RULES § 12.2).

use crate::commands::place_robot::at_home;
use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RobotId;
use crate::model::{RobotPhase, RobotPlace};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// Checks, in this order: the robot, not broken, not away, and that it can explore.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    robot: RobotId,
) -> Result<(), CommandError> {
    let instance = at_home(state, robot)?;
    let explores = registry
        .robot(instance.def())
        .is_some_and(|def| def.explore.is_some());
    if !explores || registry.exploration().is_none() || registry.rules().outside.is_none() {
        return Err(CommandError::ExplorationDisabled);
    }
    Ok(())
}

/// The robot leaves its floor, if it served one.
pub(crate) fn execute(ctx: &mut TickContext<'_>, robot: RobotId) {
    let now = ctx.state.time;
    if let Some(instance) = ctx.state.robots.get_mut(&robot) {
        instance.place = RobotPlace::Exploring {
            started: now,
            rounds: 0,
            cells: Milli::ZERO,
            phase: RobotPhase::Outbound,
        };
        ctx.events.push(SimEvent::RobotSent { robot });
    }
}
