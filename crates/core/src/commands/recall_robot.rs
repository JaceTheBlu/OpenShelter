//! `RecallRobot`: an exploring robot turns back (GAME_RULES § 12.2 and § 11.4).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RobotId;
use crate::model::{RobotPhase, RobotPlace};
use crate::state::GameState;
use crate::systems::{TickContext, exploration};
use crate::units::Ms;

/// Checks, in this order: the robot, exploring, not already coming back.
pub(crate) fn validate(state: &GameState, robot: RobotId) -> Result<(), CommandError> {
    let Some(instance) = state.robot(robot) else {
        return Err(CommandError::UnknownRobot { robot });
    };
    match instance.place() {
        RobotPlace::Exploring {
            phase: RobotPhase::Outbound,
            ..
        } => Ok(()),
        RobotPlace::Exploring { .. } => Err(CommandError::RobotAlreadyReturning { robot }),
        _ => Err(CommandError::RobotNotExploring { robot }),
    }
}

/// The way back lasts `return_ratio` of the time spent out, rounded up.
pub(crate) fn execute(ctx: &mut TickContext<'_>, robot: RobotId) {
    let Some(rules) = &ctx.registry.rules().outside else {
        return;
    };
    let now = ctx.state.time;
    let Some(instance) = ctx.state.robots.get_mut(&robot) else {
        return;
    };
    if let RobotPlace::Exploring { started, phase, .. } = &mut instance.place {
        let out = now.checked_sub(*started).unwrap_or(Ms::ZERO);
        let arrives_at = now + exploration::return_duration(out, rules.return_ratio);
        *phase = RobotPhase::Returning { arrives_at };
        ctx.events
            .push(SimEvent::RobotRecalled { robot, arrives_at });
    }
}
