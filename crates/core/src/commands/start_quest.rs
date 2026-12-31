//! `StartQuest`: a team leaves on a quest (GAME_RULES § 11.7 and § 11.10).

use std::collections::BTreeSet;

use crate::commands::start_exploration::{check_can_leave, check_care, take_care};
use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, ResidentId, TeamId};
use crate::model::{Away, LootBag, QuestPhase, QuestTeam};
use crate::queries;
use crate::state::GameState;
use crate::systems::{TickContext, quests};

/// Checks, in the order of § 11.10.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    quest: &ContentId,
    team: &[ResidentId],
    medkits: u32,
) -> Result<(), CommandError> {
    let unknown = || CommandError::UnknownQuest {
        quest: quest.clone(),
    };
    let def = registry.quest(quest).ok_or_else(unknown)?;
    let rules = registry.rules().quests.as_ref().ok_or_else(unknown)?;
    let slots = queries::quest_slots(state, registry);
    if slots == 0 {
        return Err(CommandError::NoQuestOffice);
    }
    if !queries::is_quest_available(state, registry, quest) {
        return Err(CommandError::QuestUnavailable {
            quest: quest.clone(),
        });
    }
    let teams = u32::try_from(state.quest_teams().count()).unwrap_or(u32::MAX);
    if teams >= slots {
        return Err(CommandError::QuestSlotsFull { max: slots });
    }
    let distinct: BTreeSet<&ResidentId> = team.iter().collect();
    let size = u32::try_from(team.len()).unwrap_or(u32::MAX);
    if size == 0 || size > def.team_size || distinct.len() != team.len() {
        return Err(CommandError::InvalidTeam { max: def.team_size });
    }
    for &member in team {
        check_can_leave(state, member)?;
    }
    check_care(state, registry, rules.max_carried, medkits, 0)
}

/// The members leave their rooms and the shelter; the team sets out.
pub(crate) fn execute(
    ctx: &mut TickContext<'_>,
    quest: &ContentId,
    members: Vec<ResidentId>,
    medkits: u32,
) {
    let registry = ctx.registry;
    let Some(def) = registry.quest(quest) else {
        return;
    };
    take_care(ctx.state, registry, medkits, 0);
    let id = TeamId(ctx.state.next_id());
    for &member in &members {
        ctx.state.assign(member, None);
        if let Some(person) = ctx.state.residents.get_mut(&member) {
            person.away = Some(Away::Quest { team: id });
        }
    }
    let arrives_at = ctx.state.time + quests::travel(registry, def);
    let team = QuestTeam {
        id,
        quest: def.id.clone(),
        members,
        medkits,
        phase: QuestPhase::Outbound { arrives_at },
        loot: LootBag::default(),
    };
    ctx.state.quest_teams.insert(id, team);
    ctx.events.push(SimEvent::QuestStarted {
        team: id,
        quest: def.id.clone(),
    });
}
