//! The rare visitor (GAME_RULES § 12.6), slot 12 of the step: it comes in game only, and
//! leaves in game and offline.

use crate::data::Registry;
use crate::data::defs::VisitorRulesDef;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::{IncidentOrigin, Resident, Visitor};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Bp;

/// Average effective fortune of the residents inside the shelter, rounded down; 0 without
/// resident or fortune aptitude.
pub(crate) fn average_fortune(state: &GameState, registry: &Registry) -> u64 {
    let fortune = registry.rules().fortune_aptitude.as_ref();
    let (Some(fortune), Some(bounds)) = (fortune, registry.aptitude_bounds()) else {
        return 0;
    };
    let present = state.residents().filter(|r| r.away().is_none());
    let (total, count) = present.fold((0_u64, 0_u64), |(total, count), resident| {
        let value = u64::from(resident.effective_aptitude(fortune, bounds));
        (total.saturating_add(value), count + 1)
    });
    total.checked_div(count).unwrap_or(0)
}

/// `chance_base + average fortune × chance_per_fortune`, at most certain.
fn chance(rules: &VisitorRulesDef, fortune: u64) -> Bp {
    let added = u64::from(rules.chance_per_fortune.as_bp()).saturating_mul(fortune);
    let total = u64::from(rules.chance_base.as_bp()).saturating_add(added);
    let bounded = total.min(u64::from(Bp::ONE.as_bp()));
    Bp::from_bp(u32::try_from(bounded).unwrap_or(Bp::ONE.as_bp()))
}

/// Sends away a visitor whose time is over, then lets another one come.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    if let Some(visitor) = ctx.state.visitor
        && ctx.state.time >= visitor.leaves_at
    {
        leave(ctx);
    }
    arrive(ctx);
}

fn leave(ctx: &mut TickContext<'_>) {
    ctx.state.visitor = None;
    ctx.events.push(SimEvent::VisitorLeft);
}

/// At each `check_interval`, in game, after the grace and outside raids: may bring a visitor
/// into one of the rooms with residents.
fn arrive(ctx: &mut TickContext<'_>) {
    let Some(rules) = &ctx.registry.rules().visitor else {
        return;
    };
    let now = ctx.state.time;
    let interval = rules.check_interval.as_millis();
    if ctx.offline
        || ctx.state.visitor.is_some()
        || now <= ctx.registry.rules().incident_grace
        || !now.as_millis().is_multiple_of(interval)
    {
        return;
    }
    let raid = ctx
        .state
        .incidents
        .values()
        .any(|incident| incident.origin == IncidentOrigin::Raid);
    if raid {
        return;
    }
    let fortune = average_fortune(ctx.state, ctx.registry);
    if !ctx.rng.roll_bp(chance(rules, fortune)) {
        return;
    }
    let rooms: Vec<RoomId> = ctx
        .state
        .rooms()
        .filter(|room| {
            let mut residents = room.residents().iter();
            residents.any(|id| {
                let resident = ctx.state.resident(*id);
                resident.map(Resident::away) == Some(None)
            })
        })
        .map(crate::model::Room::id)
        .collect();
    let Some(&room) = ctx.rng.pick(&rooms) else {
        return;
    };
    ctx.state.visitor = Some(Visitor {
        room,
        leaves_at: now + rules.stay,
    });
    ctx.events.push(SimEvent::VisitorAppeared { room });
}

/// `room` no longer exists: the visitor it held goes `into` the room that absorbed it, or
/// leaves.
pub(crate) fn room_gone(ctx: &mut TickContext<'_>, room: RoomId, into: Option<RoomId>) {
    let Some(visitor) = &mut ctx.state.visitor else {
        return;
    };
    if visitor.room != room {
        return;
    }
    match into {
        Some(into) => visitor.room = into,
        None => leave(ctx),
    }
}

#[cfg(test)]
#[path = "visitor_tests.rs"]
mod tests;
