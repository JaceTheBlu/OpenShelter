//! Seasons (GAME_RULES § 12.8): which are active at a date, and their gifts. Only run by
//! `SetCalendarDate`.

use crate::data::defs::SeasonDef;
use crate::events::SimEvent;
use crate::model::{CalendarDate, CrateSource};
use crate::systems::{TickContext, crates};

/// True if `date` is inside `season`, ends included; a season that starts after it ends
/// passes the new year.
pub(crate) fn is_active(season: &SeasonDef, date: CalendarDate) -> bool {
    let day = date.month_day();
    if season.start <= season.end {
        season.start <= day && day <= season.end
    } else {
        day >= season.start || day <= season.end
    }
}

/// The year in which the occurrence of `season` that holds `date` started.
pub(crate) fn occurrence(season: &SeasonDef, date: CalendarDate) -> u16 {
    if season.start > season.end && date.month_day() <= season.end {
        date.year.saturating_sub(1)
    } else {
        date.year
    }
}

/// Starts and ends the seasons for `date`, in identifier order, and gives the gifts not
/// yet given.
pub(crate) fn update(ctx: &mut TickContext<'_>, date: CalendarDate) {
    let registry = ctx.registry;
    for season in registry.seasons() {
        if !is_active(season, date) {
            if ctx.state.active_seasons.remove(&season.id) {
                let season = season.id.clone();
                ctx.events.push(SimEvent::SeasonEnded { season });
            }
            continue;
        }
        if ctx.state.active_seasons.insert(season.id.clone()) {
            ctx.events.push(SimEvent::SeasonStarted {
                season: season.id.clone(),
            });
        }
        give(ctx, season, occurrence(season, date));
    }
}

/// Gives the gift of the occurrence of `year`, once.
fn give(ctx: &mut TickContext<'_>, season: &SeasonDef, year: u16) {
    if !ctx.state.season_gifts.insert((season.id.clone(), year)) {
        return;
    }
    for (supply, &count) in &season.gift {
        let source = CrateSource::Season;
        crates::receive(ctx.state, ctx.registry, ctx.events, supply, count, source);
    }
    ctx.state.themes_owned.extend(season.themes.iter().cloned());
}

#[cfg(test)]
#[path = "seasons_tests.rs"]
mod tests;
