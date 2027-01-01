//! `RepairRobot`: a broken robot works again, for its repair cost (GAME_RULES § 12.2).

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RobotId;
use crate::model::RobotPlace;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

fn cost(state: &GameState, registry: &Registry, robot: RobotId) -> Option<Milli> {
    let def = registry.robot(state.robot(robot)?.def())?;
    Some(def.repair_cost)
}

/// Checks, in this order: the robot, broken, enough currency.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    robot: RobotId,
) -> Result<(), CommandError> {
    let Some(instance) = state.robot(robot) else {
        return Err(CommandError::UnknownRobot { robot });
    };
    if instance.place() != RobotPlace::Broken {
        return Err(CommandError::NotBroken { robot });
    }
    let needed = cost(state, registry, robot).unwrap_or(Milli::ZERO);
    let available = state.stock(&registry.rules().currency);
    if available < needed {
        return Err(CommandError::NotEnoughCurrency { needed, available });
    }
    Ok(())
}

/// Pays, then the robot is stored with its full health.
pub(crate) fn execute(ctx: &mut TickContext<'_>, robot: RobotId) {
    let registry = ctx.registry;
    let Some(needed) = cost(ctx.state, registry, robot) else {
        return;
    };
    let health = ctx
        .state
        .robot(robot)
        .and_then(|instance| registry.robot(instance.def()))
        .map_or(Milli::ZERO, |def| def.health);
    ctx.state.pay(registry, needed);
    if let Some(instance) = ctx.state.robots.get_mut(&robot) {
        instance.health = health;
        instance.place = RobotPlace::Idle;
        ctx.events.push(SimEvent::RobotRepaired { robot });
    }
}
