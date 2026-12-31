//! `AbandonQuest`: the team turns back (GAME_RULES § 11.7).

use crate::error::CommandError;
use crate::ids::TeamId;
use crate::model::{QuestOutcome, QuestPhase, QuestTeam};
use crate::state::GameState;
use crate::systems::{TickContext, quests};

/// The team exists and is not already coming home.
pub(crate) fn validate(state: &GameState, team: TeamId) -> Result<(), CommandError> {
    match state.quest_team(team).map(QuestTeam::phase) {
        None => Err(CommandError::UnknownTeam { team }),
        Some(QuestPhase::Returning { .. }) => Err(CommandError::QuestReturning { team }),
        Some(_) => Ok(()),
    }
}

/// The team comes home without reward, after the whole way.
pub(crate) fn execute(ctx: &mut TickContext<'_>, team: TeamId) {
    let registry = ctx.registry;
    let now = ctx.state.time;
    let Some(instance) = ctx.state.quest_teams.get_mut(&team) else {
        return;
    };
    let Some(quest) = registry.quest(&instance.quest) else {
        return;
    };
    instance.phase = QuestPhase::Returning {
        arrives_at: now + quests::travel(registry, quest),
        outcome: QuestOutcome::Abandoned,
    };
}
