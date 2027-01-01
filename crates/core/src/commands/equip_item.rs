//! `EquipItem`: a resident puts on a weapon or an outfit (GAME_RULES § 10.3).

use crate::data::Registry;
use crate::data::defs::ItemKind;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ItemId, ResidentId};
use crate::model::EquipSlot;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order (§ 10.9): the resident, the item, an adult, a weapon or an outfit,
/// not equipped already.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    item: ItemId,
) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    let Some(instance) = state.item(item) else {
        return Err(CommandError::UnknownItem { item });
    };
    if !person.is_adult() {
        return Err(CommandError::ResidentIsChild { resident });
    }
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    if slot_of(registry, instance.def()).is_none() {
        return Err(CommandError::NotEquippable { item });
    }
    if state.is_equipped(item) {
        return Err(CommandError::ItemInUse { item });
    }
    Ok(())
}

/// Slot an item of type `def` is equipped in; `None` for junk.
fn slot_of(registry: &Registry, def: &crate::ids::ContentId) -> Option<EquipSlot> {
    match registry.item(def)?.kind() {
        ItemKind::Weapon => Some(EquipSlot::Weapon),
        ItemKind::Outfit => Some(EquipSlot::Outfit),
        ItemKind::Pet => Some(EquipSlot::Pet),
        ItemKind::Junk => None,
    }
}

/// Puts the item in its slot; the one it replaces goes back to the inventory.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId, item: ItemId) {
    let Some(slot) = ctx
        .state
        .item(item)
        .and_then(|instance| slot_of(ctx.registry, instance.def()))
    else {
        return;
    };
    let replaced = ctx.state.set_slot(ctx.registry, resident, slot, Some(item));
    ctx.events.push(SimEvent::ItemEquipped {
        resident,
        item,
        replaced,
    });
}
