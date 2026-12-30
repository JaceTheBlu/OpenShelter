//! Test-only command: changes a stock directly, to drive the tests of the simulation loop.

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// The resource must exist.
pub(crate) fn validate(
    _state: &GameState,
    registry: &Registry,
    resource: &ContentId,
) -> Result<(), CommandError> {
    if registry.resource(resource).is_none() {
        let resource = resource.clone();
        return Err(CommandError::UnknownResource { resource });
    }
    Ok(())
}

/// Adds `amount` to the stock (saturating) and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resource: ContentId, amount: Milli) {
    let stock = ctx
        .state
        .stocks
        .entry(resource.clone())
        .or_insert(Milli::ZERO);
    *stock += amount;
    ctx.events
        .push(SimEvent::TestStockAdjusted { resource, amount });
}
