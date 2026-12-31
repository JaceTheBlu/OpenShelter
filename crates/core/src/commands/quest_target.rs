//! `QuestTarget`: the enemy the members of a team aim at (GAME_RULES § 11.8).

use crate::error::CommandError;
use crate::ids::TeamId;
use crate::model::QuestPhase;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::Milli;

/// The team exists, is fighting, and the enemy is alive.
pub(crate) fn validate(state: &GameState, team: TeamId, enemy: u32) -> Result<(), CommandError> {
    let Some(instance) = state.quest_team(team) else {
        return Err(CommandError::UnknownTeam { team });
    };
    let QuestPhase::Combat(combat) = instance.phase() else {
        return Err(CommandError::NotInCombat { team });
    };
    let foe = usize::try_from(enemy)
        .ok()
        .and_then(|index| combat.foes().get(index));
    if foe.is_none_or(|foe| foe.health() <= Milli::ZERO) {
        return Err(CommandError::UnknownEnemy { enemy });
    }
    Ok(())
}

/// Aims at it until it falls.
pub(crate) fn execute(ctx: &mut TickContext<'_>, team: TeamId, enemy: u32) {
    if let Some(instance) = ctx.state.quest_teams.get_mut(&team)
        && let QuestPhase::Combat(combat) = &mut instance.phase
    {
        combat.target = Some(enemy);
    }
}
