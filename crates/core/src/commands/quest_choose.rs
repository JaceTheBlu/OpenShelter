//! `QuestChoose`: the choice of a dialogue (GAME_RULES § 11.7).

use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::TeamId;
use crate::model::{QuestPhase, QuestTeam};
use crate::state::GameState;
use crate::systems::{TickContext, quests};

/// The team exists, waits for a choice and the option exists.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    team: TeamId,
    option: u32,
) -> Result<(), CommandError> {
    let Some(instance) = state.quest_team(team) else {
        return Err(CommandError::UnknownTeam { team });
    };
    let &QuestPhase::Dialogue { room, .. } = instance.phase() else {
        return Err(CommandError::NoDialogue { team });
    };
    let options = registry
        .quest(instance.quest())
        .and_then(|quest| quest.rooms.get(usize::try_from(room).ok()?))
        .and_then(|room| room.dialogue.as_ref())
        .map_or(0, |dialogue| dialogue.options.len());
    if usize::try_from(option).unwrap_or(usize::MAX) >= options {
        return Err(CommandError::UnknownOption { option });
    }
    Ok(())
}

/// Settles the dialogue now.
pub(crate) fn execute(ctx: &mut TickContext<'_>, team: TeamId, option: u32) {
    let now = ctx.state.time;
    let Some(&QuestPhase::Dialogue { room, .. }) = ctx.state.quest_team(team).map(QuestTeam::phase)
    else {
        return;
    };
    quests::resolve(ctx, team, room, option, now);
}
