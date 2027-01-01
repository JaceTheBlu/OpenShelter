//! `RecallExplorer`: the explorer turns back; no round is played on the way
//! (GAME_RULES § 11.4).

use crate::data::defs::JournalKind;
use crate::data::defs::PetBonus;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::{Expedition, ExpeditionPhase};
use crate::state::GameState;
use crate::systems::pets;
use crate::systems::{TickContext, exploration, journal};
use crate::units::Ms;

/// The resident exists, is exploring and is not already coming back.
pub(crate) fn validate(state: &GameState, resident: ResidentId) -> Result<(), CommandError> {
    if state.resident(resident).is_none() {
        return Err(CommandError::UnknownResident { resident });
    }
    match state.expedition(resident).map(Expedition::phase) {
        Some(ExpeditionPhase::Outbound) => Ok(()),
        Some(ExpeditionPhase::Returning { .. }) => Err(CommandError::AlreadyReturning { resident }),
        _ => Err(CommandError::NotExploring { resident }),
    }
}

/// The way back lasts `return_ratio` of the time spent out, rounded up.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    let Some(rules) = &ctx.registry.rules().outside else {
        return;
    };
    let now = ctx.state.time;
    let speed = pets::value_of(ctx.state, resident, PetBonus::ReturnSpeed);
    let Some(expedition) = ctx.state.expeditions.get_mut(&resident) else {
        return;
    };
    let out = now.checked_sub(expedition.started).unwrap_or(Ms::ZERO);
    let back = exploration::return_duration(out, rules.return_ratio);
    let arrives_at = now + pets::shortened(back, speed);
    expedition.phase = ExpeditionPhase::Returning { arrives_at };
    journal::note(ctx, resident, JournalKind::Recalled);
    ctx.events.push(SimEvent::ExplorerRecalled {
        resident,
        arrives_at,
    });
}
