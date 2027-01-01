//! `SetCalendarDate`: the host tells the core the date (GAME_RULES § 12.8).

use crate::error::CommandError;
use crate::model::CalendarDate;
use crate::systems::{TickContext, seasons};

/// The date must exist.
pub(crate) const fn validate(date: CalendarDate) -> Result<(), CommandError> {
    if date.is_valid() {
        Ok(())
    } else {
        Err(CommandError::InvalidDate)
    }
}

/// Keeps the date and moves the seasons to it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, date: CalendarDate) {
    ctx.state.calendar = Some(date);
    seasons::update(ctx, date);
}
