//! The risk of a departure, told to the player before it (GAME_RULES § 11.13). It forbids
//! nothing and changes nothing in the game.

use crate::data::Registry;
use crate::data::defs::RiskRulesDef;
use crate::ids::{ContentId, ResidentId};
use crate::model::EquipSlot;
use crate::state::GameState;
use crate::units::Bp;

/// How risky a departure is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskLevel {
    /// Nothing is missing.
    Safe,
    /// Something is missing.
    Warning,
    /// The score reaches `rules.risk.high_score`: a confirmation is due.
    High,
}

impl RiskLevel {
    /// Name given to the interface.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Warning => "warning",
            Self::High => "high",
        }
    }
}

/// What is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskReason {
    /// A member below the level needed.
    LowLevel,
    /// A member below the health needed, in percent of its maximum.
    LowHealth,
    /// Fewer medkits than needed.
    FewMedkits,
    /// Fewer anti-rad than needed.
    FewAntirads,
    /// A member without weapon.
    Unarmed,
    /// A team smaller than the quest allows.
    ShortTeam,
}

impl RiskReason {
    /// Name given to the interface.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::LowLevel => "low_level",
            Self::LowHealth => "low_health",
            Self::FewMedkits => "few_medkits",
            Self::FewAntirads => "few_antirads",
            Self::Unarmed => "unarmed",
            Self::ShortTeam => "short_team",
        }
    }

    const fn weight(self, rules: &RiskRulesDef) -> u32 {
        match self {
            Self::LowLevel => rules.low_level_weight,
            Self::LowHealth => rules.low_health_weight,
            Self::FewMedkits => rules.few_medkits_weight,
            Self::FewAntirads => rules.few_antirads_weight,
            Self::Unarmed => rules.unarmed_weight,
            Self::ShortTeam => rules.short_team_weight,
        }
    }
}

/// One thing missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiskFactor {
    /// What is missing.
    pub reason: RiskReason,
    /// The member concerned; `None`: the whole departure.
    pub resident: Option<ResidentId>,
    /// What there is (level, percent of health, count).
    pub value: u32,
    /// What is needed.
    pub needed: u32,
}

/// The risk of a departure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Risk {
    /// How risky.
    pub level: RiskLevel,
    /// What is missing, members first.
    pub factors: Vec<RiskFactor>,
}

/// Risk of sending `resident` to explore with `medkits` and `antirads`; `None` if the packs
/// give no `rules.risk` or the resident does not exist.
#[must_use]
pub fn expedition_risk(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    medkits: u32,
    antirads: u32,
) -> Option<Risk> {
    let rules = registry.rules().risk.as_ref()?;
    state.resident(resident)?;
    let mut factors = Vec::new();
    member(state, registry, resident, rules.min_level, &mut factors);
    // Without healing rules nobody can carry care.
    if registry.rules().healing.is_some() {
        short(
            RiskReason::FewMedkits,
            medkits,
            rules.min_medkits,
            &mut factors,
        );
        short(
            RiskReason::FewAntirads,
            antirads,
            rules.min_antirads,
            &mut factors,
        );
    }
    Some(judge(rules, factors))
}

/// Risk of sending `team` with `medkits` on `quest`, whose recommended level is the level
/// needed; `None` if the packs give no `rules.risk`, the quest does not exist or nobody of
/// `team` does.
#[must_use]
pub fn quest_risk(
    state: &GameState,
    registry: &Registry,
    quest: &ContentId,
    team: &[ResidentId],
    medkits: u32,
) -> Option<Risk> {
    let rules = registry.rules().risk.as_ref()?;
    let quest = registry.quest(quest)?;
    let mut factors = Vec::new();
    let mut members = 0;
    for &id in team {
        if state.resident(id).is_some() {
            members += 1;
            member(state, registry, id, quest.recommended_level, &mut factors);
        }
    }
    if members == 0 {
        return None;
    }
    if registry.rules().healing.is_some() {
        let needed = rules.quest_min_medkits;
        short(RiskReason::FewMedkits, medkits, needed, &mut factors);
    }
    short(
        RiskReason::ShortTeam,
        members,
        quest.team_size,
        &mut factors,
    );
    Some(judge(rules, factors))
}

/// What `id` lacks by itself.
fn member(
    state: &GameState,
    registry: &Registry,
    id: ResidentId,
    min_level: u32,
    factors: &mut Vec<RiskFactor>,
) {
    let (Some(person), Some(rules)) = (state.resident(id), registry.rules().risk.as_ref()) else {
        return;
    };
    let mut missing = |reason, value, needed| {
        factors.push(RiskFactor {
            reason,
            resident: Some(id),
            value,
            needed,
        });
    };
    let level = u32::from(person.level());
    if level < min_level {
        missing(RiskReason::LowLevel, level, min_level);
    }
    let full = person.max_health(registry.rules().base_max_health);
    let share = share_of(person.health().as_millis(), full.as_millis());
    if share < rules.min_health.as_bp() {
        let percent = Bp::ONE.as_bp() / 100;
        let needed = rules.min_health.as_bp() / percent;
        missing(RiskReason::LowHealth, share / percent, needed);
    }
    if registry.rules().equipment.is_some() && person.equipped(EquipSlot::Weapon).is_none() {
        missing(RiskReason::Unarmed, 0, 1);
    }
}

/// `part` of `full` in basis points, rounded down.
fn share_of(part: i64, full: i64) -> u32 {
    let one = i128::from(Bp::ONE.as_bp());
    let share = i128::from(part.max(0)) * one / i128::from(full.max(1));
    u32::try_from(share).unwrap_or(u32::MAX)
}

fn short(reason: RiskReason, value: u32, needed: u32, factors: &mut Vec<RiskFactor>) {
    if value < needed {
        factors.push(RiskFactor {
            reason,
            resident: None,
            value,
            needed,
        });
    }
}

/// Keeps the factors that weigh; each reason counts once, however many members have it.
fn judge(rules: &RiskRulesDef, mut factors: Vec<RiskFactor>) -> Risk {
    factors.retain(|factor| factor.reason.weight(rules) > 0);
    let mut counted: Vec<RiskReason> = Vec::new();
    let mut score = 0_u32;
    for factor in &factors {
        if !counted.contains(&factor.reason) {
            counted.push(factor.reason);
            score = score.saturating_add(factor.reason.weight(rules));
        }
    }
    let level = if factors.is_empty() {
        RiskLevel::Safe
    } else if score < rules.high_score {
        RiskLevel::Warning
    } else {
        RiskLevel::High
    };
    Risk { level, factors }
}

#[cfg(test)]
#[path = "risk_tests.rs"]
mod tests;
