//! A solo exploration (GAME_RULES § 11.3 and § 11.4) and why a resident is out (§ 11.0).

use serde::{Deserialize, Serialize};

use crate::ids::{ResidentId, TeamId};
use crate::model::{Journal, LootBag};
use crate::units::Ms;

/// Why a resident is out of the shelter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Away {
    /// Exploring alone: going out, coming back, or on the way back after a revival.
    Exploring,
    /// In a quest team.
    Quest {
        /// The team.
        team: TeamId,
    },
}

/// Where an exploration is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum ExpeditionPhase {
    /// Outside, one round after the other.
    Outbound,
    /// Coming back; no more round.
    Returning {
        /// Game time of the arrival.
        arrives_at: Ms,
    },
    /// Back home: the journal and the loot are kept to be shown.
    Returned,
    /// The explorer fell outside; the loot is kept.
    Fallen {
        /// Duration of the way back if revived, computed at the fall.
        return_after: Ms,
    },
}

/// The exploration of one resident.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Expedition {
    pub(crate) resident: ResidentId,
    pub(crate) started: Ms,
    /// Rounds played.
    pub(crate) rounds: u32,
    /// Medkits left.
    pub(crate) medkits: u32,
    /// Anti-rads left.
    pub(crate) antirads: u32,
    pub(crate) phase: ExpeditionPhase,
    pub(crate) loot: LootBag,
    pub(crate) journal: Journal,
}

impl Expedition {
    /// The explorer.
    #[must_use]
    pub const fn resident(&self) -> ResidentId {
        self.resident
    }

    /// Game time of the departure.
    #[must_use]
    pub const fn started(&self) -> Ms {
        self.started
    }

    /// Rounds played.
    #[must_use]
    pub const fn rounds(&self) -> u32 {
        self.rounds
    }

    /// Medkits left.
    #[must_use]
    pub const fn medkits(&self) -> u32 {
        self.medkits
    }

    /// Anti-rads left.
    #[must_use]
    pub const fn antirads(&self) -> u32 {
        self.antirads
    }

    /// Where the exploration is.
    #[must_use]
    pub const fn phase(&self) -> ExpeditionPhase {
        self.phase
    }

    /// What the explorer carries (or brought back).
    #[must_use]
    pub const fn loot(&self) -> &LootBag {
        &self.loot
    }

    /// What happened outside.
    #[must_use]
    pub const fn journal(&self) -> &Journal {
        &self.journal
    }

    /// True while the explorer is alive and out of the shelter.
    #[must_use]
    pub const fn is_outside(&self) -> bool {
        matches!(
            self.phase,
            ExpeditionPhase::Outbound | ExpeditionPhase::Returning { .. }
        )
    }
}
