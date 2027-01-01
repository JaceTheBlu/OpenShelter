//! Explorations and quests of the automatic player.

use openshelter_core::ids::ResidentId;
use openshelter_core::model::{CalendarDate, ExpeditionPhase};
use openshelter_core::queries;
use openshelter_core::units::Ms;
use openshelter_core::{Command, Simulation};

use super::{
    EXPLORATION_TIME, EXPLORER_CARE, EXPLORER_MIN_LEVEL, LEVELS_PER_FAILURE, MAX_EXPLORERS,
    POPULATION_TO_LEAVE, Player, QUEST_CARE, RECALL_UNDER_PERCENT,
};

const DAY_MS: u64 = 86_400_000;

impl Player {
    /// Sends a team on the first available quest; its dialogues are answered by their timeout.
    pub(super) fn quest(&self, sim: &mut Simulation) {
        if sim.state().quest_teams().next().is_some() {
            return;
        }
        let first = queries::available_quests(sim.state(), sim.registry())
            .first()
            .map(|id| (*id).clone());
        let Some(id) = first else {
            return;
        };
        let Some((size, level)) = sim
            .registry()
            .quest(&id)
            .map(|q| (q.team_size, q.recommended_level))
        else {
            return;
        };
        let failures = self.failures.get(&id).copied().unwrap_or(0);
        let level = level + LEVELS_PER_FAILURE * failures;
        // A full team of the level asked, else the player waits.
        let team: Vec<ResidentId> = who_can_leave(sim)
            .into_iter()
            .filter(|&id| {
                sim.state()
                    .resident(id)
                    .is_some_and(|r| u32::from(r.level()) >= level)
            })
            .take(usize::try_from(size).unwrap_or(0))
            .collect();
        if team.len() < usize::try_from(size).unwrap_or(0) {
            return;
        }
        for medkits in [QUEST_CARE, 0] {
            let command = Command::StartQuest {
                quest: id.clone(),
                team: team.clone(),
                medkits,
            };
            if sim.apply(command).is_ok() {
                break;
            }
        }
    }
}

/// Tells the game the date, one day of game time per day from 1 June 2027 (no season then),
/// so that the quests of the day rotate (GAME_RULES § 13.2).
pub(super) fn tell_date(sim: &mut Simulation) {
    let elapsed = sim.state().time().as_millis() / DAY_MS;
    let (month, day) = if elapsed < 30 {
        (6, elapsed + 1)
    } else {
        (7, (elapsed - 30) % 31 + 1)
    };
    let date = CalendarDate {
        year: 2027,
        month,
        day: u8::try_from(day).unwrap_or(1),
    };
    if sim.state().calendar() != Some(date) {
        let _ = sim.apply(Command::SetCalendarDate { date });
    }
}

/// Adults who may leave in good health, the most experienced first, while enough stay behind.
fn who_can_leave(sim: &Simulation) -> Vec<ResidentId> {
    if sim.state().population() < POPULATION_TO_LEAVE {
        return Vec::new();
    }
    let base = sim.registry().rules().base_max_health;
    let mut free: Vec<(u8, bool, ResidentId)> = sim
        .state()
        .residents()
        .filter(|r| r.is_adult() && r.away().is_none() && r.pregnancy().is_none())
        // Full health for its radiation, which only an anti-rad removes.
        .filter(|r| {
            let radiation = r.radiation().as_millis();
            let max = r.max_health(base).as_millis();
            r.health().as_millis() >= max - radiation && radiation * 4 < max
        })
        .map(|r| (r.level(), r.room().is_none(), r.id()))
        .collect();
    free.sort_by(|a, b| b.cmp(a));
    free.into_iter().map(|(_, _, id)| id).collect()
}

pub(super) fn explore(sim: &mut Simulation) {
    let now = sim.state().time();
    let out: Vec<(ResidentId, Ms)> = sim
        .state()
        .expeditions()
        .filter(|e| e.phase() == ExpeditionPhase::Outbound)
        .map(|e| (e.resident(), e.started()))
        .collect();
    let base = sim.registry().rules().base_max_health;
    for &(resident, started) in &out {
        let hurt = sim.state().resident(resident).is_some_and(|r| {
            let max = r.max_health(base).as_millis() - r.radiation().as_millis();
            r.health().as_millis() * 100 < max * RECALL_UNDER_PERCENT
        });
        if hurt
            || now
                .checked_sub(started)
                .is_some_and(|t| t >= EXPLORATION_TIME)
        {
            let _ = sim.apply(Command::RecallExplorer { resident });
        }
    }
    let busy = sim.state().expeditions().count();
    let wanted = MAX_EXPLORERS.min(usize::try_from(sim.state().population() / 8).unwrap_or(0));
    let seasoned: Vec<ResidentId> = who_can_leave(sim)
        .into_iter()
        .filter(|&id| {
            sim.state()
                .resident(id)
                .is_some_and(|r| r.level() >= EXPLORER_MIN_LEVEL)
        })
        .collect();
    for resident in seasoned.into_iter().take(wanted.saturating_sub(busy)) {
        // Fewer supplies when the stock is short, none as a last resort.
        for care in [EXPLORER_CARE, QUEST_CARE, 0] {
            let command = Command::StartExploration {
                resident,
                medkits: care,
                antirads: care,
            };
            if sim.apply(command).is_ok() {
                break;
            }
        }
    }
}
