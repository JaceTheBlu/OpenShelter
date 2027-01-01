//! `PlaceRobot`: a robot serves a floor, or is stored (GAME_RULES § 12.2).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RobotId;
use crate::model::{Robot, RobotPlace};
use crate::state::GameState;
use crate::systems::TickContext;

/// The robot `robot`, if it is at home and works.
pub(super) fn at_home(state: &GameState, robot: RobotId) -> Result<&Robot, CommandError> {
    let Some(instance) = state.robot(robot) else {
        return Err(CommandError::UnknownRobot { robot });
    };
    match instance.place() {
        RobotPlace::Broken => Err(CommandError::RobotBroken { robot }),
        RobotPlace::Exploring { .. } => Err(CommandError::RobotAway { robot }),
        RobotPlace::Idle | RobotPlace::Floor { .. } => Ok(instance),
    }
}

/// Checks, in this order: the robot, not broken, not away, the floor inside the grid, no
/// other robot on it.
pub(crate) fn validate(
    state: &GameState,
    robot: RobotId,
    floor: Option<u8>,
) -> Result<(), CommandError> {
    at_home(state, robot)?;
    let Some(floor) = floor else {
        return Ok(());
    };
    if floor >= state.grid().floors() {
        return Err(CommandError::OutOfGrid { column: 0, floor });
    }
    if state
        .robots()
        .any(|other| other.id() != robot && other.floor() == Some(floor))
    {
        return Err(CommandError::FloorTaken { floor });
    }
    Ok(())
}

/// Moves the robot.
pub(crate) fn execute(ctx: &mut TickContext<'_>, robot: RobotId, floor: Option<u8>) {
    if let Some(instance) = ctx.state.robots.get_mut(&robot) {
        instance.place = floor.map_or(RobotPlace::Idle, |floor| RobotPlace::Floor { floor });
        ctx.events.push(SimEvent::RobotPlaced { robot, floor });
    }
}
