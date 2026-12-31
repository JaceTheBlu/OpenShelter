//! `QuestUseMedkit`: heals a member with a medkit of the team (GAME_RULES § 11.8).

use crate::commands::use_medkit::healed_by;
use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, TeamId};
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// The team exists, the resident is one of its living members and is injured, and the team
/// has a medkit.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    team: TeamId,
    resident: ResidentId,
) -> Result<(), CommandError> {
    let Some(instance) = state.quest_team(team) else {
        return Err(CommandError::UnknownTeam { team });
    };
    let member = instance.members().contains(&resident);
    let Some(person) = state.resident(resident).filter(|_| member) else {
        return Err(CommandError::NotInTeam { resident });
    };
    let Some(healing) = &registry.rules().healing else {
        return Err(CommandError::HealingUnavailable);
    };
    if healed_by(registry, healing, person) == Milli::ZERO {
        return Err(CommandError::NotInjured { resident });
    }
    if instance.medkits() == 0 {
        return Err(CommandError::NoMedkitLeft);
    }
    Ok(())
}

/// Takes a medkit of the team and heals.
pub(crate) fn execute(ctx: &mut TickContext<'_>, team: TeamId, resident: ResidentId) {
    let registry = ctx.registry;
    let Some(healing) = &registry.rules().healing else {
        return;
    };
    let Some(person) = ctx.state.residents.get_mut(&resident) else {
        return;
    };
    let healed = healed_by(registry, healing, person);
    person.health += healed;
    if let Some(instance) = ctx.state.quest_teams.get_mut(&team) {
        instance.medkits = instance.medkits.saturating_sub(1);
    }
    ctx.events.push(SimEvent::MedkitUsed { resident, healed });
}
