//! Service robots (GAME_RULES § 12.2): slot 3 of the step (collection), slot 9 (fight, after
//! the residents).

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, RobotId, RoomId};
use crate::model::{Robot, RobotPlace, RoomState};
use crate::state::GameState;
use crate::systems::{TickContext, periods_crossed, progression};
use crate::units::Milli;

/// Receives a new robot of type `def`: kept, or turned into currency above
/// `rules.robots.max_count`. Does nothing for an unknown robot type.
pub(crate) fn receive(state: &mut GameState, registry: &Registry, def: &ContentId) {
    let (Some(robot), Some(rules)) = (registry.robot(def), &registry.rules().robots) else {
        return;
    };
    let held = u32::try_from(state.robots.len()).unwrap_or(u32::MAX);
    if held >= rules.max_count {
        state.earn(registry, rules.fallback);
        return;
    }
    let id = RobotId(state.next_id());
    let robot = Robot {
        id,
        def: robot.id.clone(),
        health: robot.health,
        place: RobotPlace::Idle,
    };
    state.robots.insert(id, robot);
}

/// Each placed robot whose collection is due takes the ready production room of smallest
/// column on its floor, like `Collect` (in game only: offline, rooms are collected already).
pub(crate) fn collect(ctx: &mut TickContext<'_>) {
    if ctx.state.robots.is_empty() {
        return;
    }
    let (now, step, registry) = (ctx.state.time, ctx.step, ctx.registry);
    let due: Vec<u8> = ctx
        .state
        .robots
        .values()
        .filter_map(|robot| {
            let floor = robot.floor()?;
            let period = registry.robot(&robot.def)?.collect_interval;
            (periods_crossed(now, step, period) > 0).then_some(floor)
        })
        .collect();
    for floor in due {
        if let Some(room) = ready_room(ctx, floor) {
            crate::commands::collect::execute(ctx, room);
        }
    }
}

/// The ready production room of `floor` with the smallest column.
fn ready_room(ctx: &TickContext<'_>, floor: u8) -> Option<RoomId> {
    let registry = ctx.registry;
    ctx.state
        .rooms()
        .filter(|room| {
            room.floor() == floor
                && room.state() == RoomState::Ready
                && registry
                    .room(room.def())
                    .is_some_and(|def| def.production.is_some())
        })
        .min_by_key(|room| room.column())
        .map(crate::model::Room::id)
}

/// The room of `floor` with an incident inside, the leftmost one.
fn burning_room(state: &GameState, floor: u8) -> Option<RoomId> {
    state
        .incidents
        .iter()
        .filter(|(_, incident)| !incident.is_at_door())
        .filter_map(|(id, _)| state.room(*id))
        .filter(|room| room.floor() == floor)
        .min_by_key(|room| room.column())
        .map(crate::model::Room::id)
}

/// One second of fight of every placed robot, by identifier.
pub(crate) fn fight(ctx: &mut TickContext<'_>) {
    let placed: Vec<RobotId> = ctx
        .state
        .robots
        .values()
        .filter(|robot| robot.floor().is_some())
        .map(Robot::id)
        .collect();
    for robot in placed {
        fight_one(ctx, robot);
    }
}

fn fight_one(ctx: &mut TickContext<'_>, id: RobotId) {
    let registry = ctx.registry;
    let Some(robot) = ctx.state.robots.get(&id) else {
        return;
    };
    let (Some(floor), Some(dealt)) = (
        robot.floor(),
        registry.robot(&robot.def).map(|def| def.combat_dps),
    ) else {
        return;
    };
    let Some(room) = burning_room(ctx.state, floor) else {
        return;
    };
    let Some(incident) = ctx.state.incidents.get_mut(&room) else {
        return;
    };
    let Some(def) = registry.incident(&incident.def) else {
        return;
    };
    incident.health -= dealt;
    if incident.health <= Milli::ZERO {
        ctx.state.incidents.remove(&room);
        progression::grant_room_xp(ctx.state, registry, ctx.events, room, def.xp_reward);
        let incident = def.id.clone();
        ctx.events
            .push(SimEvent::IncidentResolved { room, incident });
        return;
    }
    if let Some(robot) = ctx.state.robots.get_mut(&id) {
        robot.health = (robot.health - def.damage_per_second).max(Milli::ZERO);
        if robot.health == Milli::ZERO {
            robot.place = RobotPlace::Broken;
            ctx.events.push(SimEvent::RobotBroken { robot: id });
        }
    }
}

#[cfg(test)]
#[path = "robots_tests.rs"]
mod tests;
