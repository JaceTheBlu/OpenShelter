//! `QuestCritical`: arms the critical attack of a member; the closer to half a turn of the
//! indicator, the stronger (GAME_RULES § 11.8).

use crate::data::defs::QuestRulesDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ResidentId, TeamId};
use crate::model::QuestPhase;
use crate::state::GameState;
use crate::systems::TickContext;
use crate::units::{Bp, Ms};

/// The team exists, the resident is one of its living members, the team is fighting and the
/// gauge of the member is full.
pub(crate) fn validate(
    state: &GameState,
    team: TeamId,
    resident: ResidentId,
) -> Result<(), CommandError> {
    let Some(instance) = state.quest_team(team) else {
        return Err(CommandError::UnknownTeam { team });
    };
    if !instance.members().contains(&resident) || state.resident(resident).is_none() {
        return Err(CommandError::NotInTeam { resident });
    }
    let QuestPhase::Combat(combat) = instance.phase() else {
        return Err(CommandError::NotInCombat { team });
    };
    let ready = combat
        .fighters()
        .iter()
        .any(|f| f.resident() == resident && f.ready_at().is_some());
    if !ready {
        return Err(CommandError::CriticalNotReady { resident });
    }
    Ok(())
}

/// Multiplier of a command given `since_ready` after the gauge filled, and whether the
/// timing is perfect: the maximum within `crit_perfect` of half a turn, else from the
/// minimum to the maximum as the distance to half a turn shrinks.
pub(crate) fn multiplier(rules: &QuestRulesDef, since_ready: Ms) -> (Bp, bool) {
    let cycle = rules.crit_cycle.as_millis();
    let half = cycle / 2;
    let phase = since_ready.as_millis().checked_rem(cycle).unwrap_or(0);
    let gap = phase.abs_diff(half);
    if gap <= rules.crit_perfect.as_millis() {
        return (rules.crit_max_multiplier, true);
    }
    let one = u64::from(Bp::ONE.as_bp());
    let lost = gap.saturating_mul(one).checked_div(half).unwrap_or(one);
    let quality = one.saturating_sub(lost);
    let min = u64::from(rules.crit_min_multiplier.as_bp());
    let span = u64::from(rules.crit_max_multiplier.as_bp()).saturating_sub(min);
    let value = min.saturating_add(span.saturating_mul(quality) / one);
    (Bp::from_bp(u32::try_from(value).unwrap_or(u32::MAX)), false)
}

/// Arms the attack and empties the gauge.
pub(crate) fn execute(ctx: &mut TickContext<'_>, team: TeamId, resident: ResidentId) {
    let now = ctx.state.time;
    let Some(rules) = &ctx.registry.rules().quests else {
        return;
    };
    let Some(instance) = ctx.state.quest_teams.get_mut(&team) else {
        return;
    };
    let QuestPhase::Combat(combat) = &mut instance.phase else {
        return;
    };
    let Some(fighter) = combat.fighters.iter_mut().find(|f| f.resident == resident) else {
        return;
    };
    let Some(ready_at) = fighter.ready_at.take() else {
        return;
    };
    let since = now.checked_sub(ready_at).unwrap_or(Ms::ZERO);
    let (multiplier, perfect) = multiplier(rules, since);
    fighter.armed = Some(multiplier);
    fighter.gauge = Bp::from_bp(0);
    ctx.events.push(SimEvent::CriticalArmed {
        team,
        resident,
        multiplier,
        perfect,
    });
}
