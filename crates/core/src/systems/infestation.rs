//! Vermin that appear by position (GAME_RULES § 13.3): a check of its own, which draws the
//! vermin first, then an occupied room, the rooms they prefer weighing more.
//!
//! Not a system of its own: it runs with the `incidents` system, whose incidents they are.

use crate::data::defs::{IncidentDef, SpawnDef, SpawnPlace};
use crate::ids::RoomId;
use crate::model::{IncidentOrigin, Room};
use crate::state::GameState;
use crate::systems::{TickContext, incidents, modes};

/// At each multiple of `infestation.check_interval_seconds` after the grace delay, if no
/// incident of random origin is active, a draw of `infestation.chance` starts the vermin
/// drawn among those allowed by the population.
pub(crate) fn check(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let rules = registry.rules();
    let Some(infestation) = &rules.infestation else {
        return;
    };
    let now = ctx.state.time;
    let interval = infestation.check_interval.as_millis();
    if now <= rules.incident_grace || !now.as_millis().is_multiple_of(interval) {
        return;
    }
    let random_active = ctx
        .state
        .incidents
        .values()
        .any(|incident| incident.origin == IncidentOrigin::Random);
    let multiplier = modes::of(ctx.state, registry).incident_chance;
    if random_active
        || !ctx
            .rng
            .roll_bp(modes::chance(infestation.chance, multiplier))
    {
        return;
    }
    let population = ctx.state.population();
    let vermin: Vec<(&IncidentDef, SpawnDef)> = registry
        .incidents()
        .filter(|def| def.min_population <= population)
        .filter_map(|def| Some((def, def.spawn?)))
        .collect();
    let Some(&(def, spawn)) = ctx.rng.pick(&vermin) else {
        return;
    };
    let rooms = candidates(ctx.state, ctx.registry.entrance().map(|e| &e.id), spawn);
    let weights: Vec<u32> = rooms.iter().map(|(_, weight)| *weight).collect();
    let Some(&(room, _)) = ctx.rng.pick_weighted(&weights).and_then(|i| rooms.get(i)) else {
        return;
    };
    let def = def.id.clone();
    incidents::start(ctx, room, &def, IncidentOrigin::Random);
}

/// Rooms where the vermin can appear, by identifier, each with its weight: occupied, without
/// incident, not the entrance.
fn candidates(
    state: &GameState,
    entrance: Option<&crate::ids::ContentId>,
    spawn: SpawnDef,
) -> Vec<(RoomId, u32)> {
    state
        .rooms()
        .filter(|room| !room.residents().is_empty() && !state.has_incident(room.id()))
        .filter(|room| Some(room.def()) != entrance)
        .map(|room| {
            let preferred = match spawn.place {
                SpawnPlace::Edge => is_outermost(state, room),
                SpawnPlace::Deep => state.rooms().all(|other| other.floor() <= room.floor()),
            };
            (room.id(), if preferred { spawn.weight } else { 1 })
        })
        .collect()
}

/// True if no room of the floor of `room` is further left, or none is further right.
fn is_outermost(state: &GameState, room: &Room) -> bool {
    let floor = || state.rooms().filter(|other| other.floor() == room.floor());
    floor().all(|other| other.column() >= room.column())
        || floor().all(|other| other.column() <= room.column())
}

#[cfg(test)]
#[path = "infestation_tests.rs"]
mod tests;
