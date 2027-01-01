//! `CatchVisitor`: takes what the rare visitor carries (GAME_RULES § 12.6).

use crate::data::Registry;
use crate::data::defs::VisitorRulesDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::model::CrateSource;
use crate::state::GameState;
use crate::systems::{TickContext, crates, modes, visitor};
use crate::units::Milli;

/// Checks, in this order: a visitor is there, it is in `room`.
pub(crate) fn validate(state: &GameState, room: RoomId) -> Result<(), CommandError> {
    let present = state
        .visitor
        .filter(|visitor| state.time < visitor.leaves_at)
        .ok_or(CommandError::NoVisitor)?;
    if present.room != room {
        return Err(CommandError::WrongRoom { room });
    }
    Ok(())
}

/// Draws the currency, then the crate, and the visitor is gone.
pub(crate) fn execute(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let Some(rules) = &registry.rules().visitor else {
        return;
    };
    ctx.state.visitor = None;
    let amount = drawn(ctx, registry, rules);
    let cells = ctx.state.store(&registry.rules().currency, amount);
    let supply = match &rules.supply {
        Some(supply) if ctx.rng.roll_bp(rules.crate_chance) => Some(supply.clone()),
        _ => None,
    };
    ctx.events.push(SimEvent::VisitorCaught {
        cells,
        supply: supply.clone(),
    });
    if let Some(supply) = supply {
        let source = CrateSource::Visitor;
        crates::receive(ctx.state, registry, ctx.events, &supply, 1, source);
    }
}

/// `range × (100 + average fortune × weight) / 100`, times the reward of the mode and the
/// multiplier of each active season.
fn drawn(ctx: &mut TickContext<'_>, registry: &Registry, rules: &VisitorRulesDef) -> Milli {
    let low = i64::from(rules.cells_min);
    let high = i64::from(rules.cells_max).saturating_add(1);
    let units = ctx.rng.range(low, high);
    let fortune = visitor::average_fortune(ctx.state, registry);
    let weight = u64::from(rules.cells_fortune_weight);
    let percent = fortune.saturating_mul(weight).saturating_add(100);
    let percent = i64::try_from(percent).unwrap_or(i64::MAX);
    // 10 = 1 000 milli-units / 100 percent.
    let amount = Milli::from_millis(units.saturating_mul(percent).saturating_mul(10));
    let amount = amount.scale_bp(modes::of(ctx.state, registry).reward);
    ctx.state
        .active_seasons
        .iter()
        .filter_map(|id| registry.season(id))
        .fold(amount, |amount, season| {
            amount.scale_bp(season.visitor_reward)
        })
}
