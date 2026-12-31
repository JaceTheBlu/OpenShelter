//! `UnequipItem`: a resident puts an item back in the inventory (GAME_RULES § 10.3).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::EquipSlot;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order (§ 10.9): the resident, something in the slot.
pub(crate) fn validate(
    state: &GameState,
    resident: ResidentId,
    slot: EquipSlot,
) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    if person.equipped(slot).is_none() {
        return Err(CommandError::SlotEmpty { resident, slot });
    }
    Ok(())
}

/// Empties the slot: the item stays in the inventory, even above its capacity (§ 10.2).
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId, slot: EquipSlot) {
    if let Some(item) = ctx.state.set_slot(ctx.registry, resident, slot, None) {
        ctx.events.push(SimEvent::ItemUnequipped { resident, item });
    }
}
