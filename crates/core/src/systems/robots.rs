//! Service robots (GAME_RULES § 12.2): slot 3 of the step (collection), slot 9 (fight, after
//! the residents), slot 10 (exploration, offline included).

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, RobotId, RoomId};
use crate::model::{Robot, RobotPhase, RobotPlace, RoomState};
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::{TickContext, exploration, periods_crossed, progression};
use crate::units::{Bp, Milli, Ms};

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
    let more = modes::of(ctx.state, registry).incident_damage;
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
    let damage = def.damage_per_second.scale_bp(more);
    if let Some(robot) = ctx.state.robots.get_mut(&id) {
        robot.health = (robot.health - damage).max(Milli::ZERO);
        if robot.health == Milli::ZERO {
            robot.place = RobotPlace::Broken;
            ctx.events.push(SimEvent::RobotBroken { robot: id });
        }
    }
}

/// What an exploring robot does next.
enum Next {
    /// Plays a round.
    Round,
    /// Turns back, having been out for its longest time.
    Return(Ms),
    /// Comes home.
    Arrive(Milli),
    Nothing,
}

/// The rounds, returns and arrivals due of every exploring robot, by identifier.
pub(crate) fn explore(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let (Some(def), Some(rules)) = (registry.exploration(), &registry.rules().outside) else {
        return;
    };
    let exploring: Vec<RobotId> = ctx
        .state
        .robots
        .values()
        .filter(|robot| matches!(robot.place, RobotPlace::Exploring { .. }))
        .map(Robot::id)
        .collect();
    for id in exploring {
        loop {
            match next(ctx.state, registry, id, def.round, rules.return_ratio) {
                Next::Round => play_round(ctx, id),
                Next::Return(arrives_at) => turn_back(ctx.state, id, arrives_at),
                Next::Arrive(cells) => {
                    arrive(ctx, id, cells);
                    break;
                }
                Next::Nothing => break,
            }
        }
    }
}

fn next(state: &GameState, registry: &Registry, id: RobotId, round: Ms, ratio: Bp) -> Next {
    let Some(robot) = state.robot(id) else {
        return Next::Nothing;
    };
    let RobotPlace::Exploring {
        started,
        rounds,
        cells,
        phase,
    } = robot.place
    else {
        return Next::Nothing;
    };
    let now = state.time;
    if let RobotPhase::Returning { arrives_at } = phase {
        return if arrives_at <= now {
            Next::Arrive(cells)
        } else {
            Next::Nothing
        };
    }
    let Some(explore) = registry.robot(&robot.def).and_then(|def| def.explore) else {
        return Next::Nothing;
    };
    let end = started + explore.max_time;
    let due = started + round * u64::from(rounds.saturating_add(1));
    if due <= now && due <= end {
        Next::Round
    } else if end <= now {
        Next::Return(end + exploration::return_duration(explore.max_time, ratio))
    } else {
        Next::Nothing
    }
}

/// One round: currency only, no encounter and no radiation.
fn play_round(ctx: &mut TickContext<'_>, id: RobotId) {
    let registry = ctx.registry;
    let Some(robot) = ctx.state.robots.get_mut(&id) else {
        return;
    };
    let Some(explore) = registry.robot(&robot.def).and_then(|def| def.explore) else {
        return;
    };
    let max = i64::from(explore.cells_max).saturating_add(1);
    let found = ctx.rng.range(i64::from(explore.cells_min), max);
    if let RobotPlace::Exploring { rounds, cells, .. } = &mut robot.place {
        *rounds = rounds.saturating_add(1);
        *cells += Milli::from_units(found);
    }
}

fn turn_back(state: &mut GameState, id: RobotId, arrives_at: Ms) {
    if let Some(robot) = state.robots.get_mut(&id)
        && let RobotPlace::Exploring { phase, .. } = &mut robot.place
    {
        *phase = RobotPhase::Returning { arrives_at };
    }
}

/// The currency goes to the stock and the robot is stored.
fn arrive(ctx: &mut TickContext<'_>, robot: RobotId, cells: Milli) {
    let registry = ctx.registry;
    ctx.state.earn(registry, cells);
    if let Some(gains) = ctx.offline_gains.as_deref_mut() {
        let currency = registry.rules().currency.clone();
        *gains.entry(currency).or_default() += cells;
    }
    if let Some(instance) = ctx.state.robots.get_mut(&robot) {
        instance.place = RobotPlace::Idle;
        ctx.events.push(SimEvent::RobotReturned { robot, cells });
    }
}

#[cfg(test)]
#[path = "robots_tests.rs"]
mod tests;
