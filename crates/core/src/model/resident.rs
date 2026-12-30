//! A resident of the shelter (GAME_RULES § 3).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::defs::AptitudeBounds;
use crate::ids::{ContentId, ResidentId, RoomId};
use crate::units::{Bp, Milli};

/// Morale factor of a resident at morale 0 (GAME_RULES § 3.4: `0.5 + morale / 200`).
const MORALE_FACTOR_AT_ZERO: Bp = Bp::from_bp(5_000);
/// Morale factor added by each point of morale: 1 / 200 = 50 basis points.
const MORALE_FACTOR_PER_POINT: u32 = 50;

/// Sex of a resident, drawn 50/50 (GAME_RULES § 3.2; used by the couples of phase 2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sex {
    /// Female: first name from `first_names.female`.
    Female,
    /// Male: first name from `first_names.male`.
    Male,
}

/// A resident of the shelter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resident {
    pub(crate) id: ResidentId,
    pub(crate) first_name: String,
    pub(crate) last_name: String,
    pub(crate) sex: Sex,
    pub(crate) level: u8,
    pub(crate) xp: u32,
    /// Base value of each aptitude, by identifier.
    pub(crate) aptitudes: BTreeMap<ContentId, u32>,
    /// Morale, 0 to 100 (GAME_RULES § 3.4).
    pub(crate) morale: u8,
    /// Health, in milli-points.
    pub(crate) health: Milli,
    /// Radiation, in milli-points.
    pub(crate) radiation: Milli,
    /// Room the resident works in; `None`: waiting in the entrance (GAME_RULES § 3.3).
    pub(crate) room: Option<RoomId>,
}

impl Resident {
    /// Identifier.
    #[must_use]
    pub const fn id(&self) -> ResidentId {
        self.id
    }

    /// First name.
    #[must_use]
    pub fn first_name(&self) -> &str {
        &self.first_name
    }

    /// Last name.
    #[must_use]
    pub fn last_name(&self) -> &str {
        &self.last_name
    }

    /// Sex.
    #[must_use]
    pub const fn sex(&self) -> Sex {
        self.sex
    }

    /// Level.
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// Experience points.
    #[must_use]
    pub const fn xp(&self) -> u32 {
        self.xp
    }

    /// Base value of `aptitude` (0 if the resident has none for it).
    #[must_use]
    pub fn base_aptitude(&self, aptitude: &ContentId) -> u32 {
        self.aptitudes.get(aptitude).copied().unwrap_or(0)
    }

    /// Effective value of `aptitude` (GAME_RULES § 3.1): base value bounded to
    /// `[base_min, base_max]`, plus the equipment bonus bounded to `bonus_max`. The bonus
    /// is 0 until the equipment of phase 3.
    #[must_use]
    pub fn effective_aptitude(&self, aptitude: &ContentId, bounds: &AptitudeBounds) -> u32 {
        let base = self
            .base_aptitude(aptitude)
            .clamp(bounds.base_min, bounds.base_max);
        let bonus: u32 = 0;
        base.saturating_add(bonus.min(bounds.bonus_max))
    }

    /// Morale, 0 to 100.
    #[must_use]
    pub const fn morale(&self) -> u8 {
        self.morale
    }

    /// Morale factor used by the production (GAME_RULES § 3.4): `0.5 + morale / 200`,
    /// from 5 000 to 10 000 basis points. Exact in basis points.
    #[must_use]
    pub fn morale_factor(&self) -> Bp {
        let points = u32::from(self.morale).saturating_mul(MORALE_FACTOR_PER_POINT);
        MORALE_FACTOR_AT_ZERO + Bp::from_bp(points)
    }

    /// Health, in milli-points.
    #[must_use]
    pub const fn health(&self) -> Milli {
        self.health
    }

    /// Radiation, in milli-points.
    #[must_use]
    pub const fn radiation(&self) -> Milli {
        self.radiation
    }

    /// Room the resident works in; `None` if waiting in the entrance.
    #[must_use]
    pub const fn room(&self) -> Option<RoomId> {
        self.room
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::fixture_sim;

    #[test]
    fn morale_factor_goes_from_one_half_to_one() {
        let sim = fixture_sim("test_minimal");
        let mut resident = sim.state().resident(ResidentId(3)).unwrap().clone();
        // 0.5 + 0 / 200 = 0.5 = 5 000 bp.
        resident.morale = 0;
        assert_eq!(resident.morale_factor(), Bp::from_bp(5_000));
        // 0.5 + 50 / 200 = 0.75 = 7 500 bp.
        resident.morale = 50;
        assert_eq!(resident.morale_factor(), Bp::from_bp(7_500));
        // 0.5 + 37 / 200 = 0.685 = 6 850 bp.
        resident.morale = 37;
        assert_eq!(resident.morale_factor(), Bp::from_bp(6_850));
        // 0.5 + 100 / 200 = 1.0 = 10 000 bp.
        resident.morale = 100;
        assert_eq!(resident.morale_factor(), Bp::ONE);
    }
}
