//! Life of the residents (GAME_RULES § 9.4): stage, bond and courtship.

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, ResidentId};
use crate::units::Ms;

/// Stage of life of a resident.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    /// Works, trains, fights and gains experience.
    #[default]
    Adult,
    /// Does none of that until it grows up.
    Child {
        /// Instant at which the child becomes an adult.
        grows_at: Ms,
    },
}

/// Bond of a couple, held by both partners.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bond {
    /// The other resident of the couple.
    pub partner: ResidentId,
    /// Instant at which the bond ends.
    pub until: Ms,
}

/// Pregnancy of a woman.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pregnancy {
    /// The father, who may have left the shelter since.
    pub father: ResidentId,
    /// Rarity of the father at the start of the pregnancy; `None` is the default one.
    pub father_rarity: Option<ContentId>,
    /// Instant from which the child is born, as soon as there is room.
    pub due: Ms,
    /// `child_rarity` value of the pet of the father at the start, in basis points.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub father_pet_bonus: u32,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // the signature serde asks for
const fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// Courtship in progress in a housing room, at most one per room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Courtship {
    /// The woman.
    pub female: ResidentId,
    /// The man.
    pub male: ResidentId,
    /// Progress in basis points × milliseconds; done at 10 000 × 1 000.
    pub progress: u64,
}

impl Courtship {
    /// True if `resident` is one of the two.
    #[must_use]
    pub fn involves(&self, resident: ResidentId) -> bool {
        self.female == resident || self.male == resident
    }
}
