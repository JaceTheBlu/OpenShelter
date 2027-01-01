//! `TestGiveRobot` (test only): the shelter receives a robot (GAME_RULES § 12.2).

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::systems::{TickContext, robots};

/// Checks that the robot type exists.
pub(crate) fn validate(registry: &Registry, def: &ContentId) -> Result<(), CommandError> {
    if registry.robot(def).is_none() {
        return Err(CommandError::UnknownRobotType { def: def.clone() });
    }
    Ok(())
}

/// Receives the robot.
pub(crate) fn execute(ctx: &mut TickContext<'_>, def: &ContentId) {
    robots::receive(ctx.state, ctx.registry, def);
}
