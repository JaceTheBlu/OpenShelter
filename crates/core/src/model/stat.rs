//! Keys of the counters that the objectives measure (GAME_RULES § 12.4).

use std::fmt;

use serde::{Deserialize, Serialize};

/// What a counter measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StatKind {
    /// Units of a resource collected.
    Collected,
    /// Rooms built.
    RoomsBuilt,
    /// Rooms upgraded.
    RoomsUpgraded,
    /// Incidents resolved.
    IncidentsResolved,
    /// Rushes succeeded.
    RushesSucceeded,
    /// Levels gained.
    LevelUps,
    /// Residents arrived.
    Arrivals,
    /// Aptitude points trained.
    AptitudePoints,
    /// Medkits used.
    MedkitsUsed,
    /// Residents revived.
    Revives,
    /// Crafts collected.
    ItemsCrafted,
    /// Items recycled.
    ItemsScrapped,
    /// Exploration rounds played.
    ExploreRounds,
    /// Enemies defeated.
    EnemiesDefeated,
    /// Quests completed.
    QuestsCompleted,
    /// Crates opened.
    CratesOpened,
    /// Visitors caught.
    VisitorsCaught,
}

impl StatKind {
    /// Every kind, in the order of the rules.
    pub const ALL: [Self; 17] = [
        Self::Collected,
        Self::RoomsBuilt,
        Self::RoomsUpgraded,
        Self::IncidentsResolved,
        Self::RushesSucceeded,
        Self::LevelUps,
        Self::Arrivals,
        Self::AptitudePoints,
        Self::MedkitsUsed,
        Self::Revives,
        Self::ItemsCrafted,
        Self::ItemsScrapped,
        Self::ExploreRounds,
        Self::EnemiesDefeated,
        Self::QuestsCompleted,
        Self::CratesOpened,
        Self::VisitorsCaught,
    ];

    /// Name of the kind, as in the objective files.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Collected => "collected",
            Self::RoomsBuilt => "rooms_built",
            Self::RoomsUpgraded => "rooms_upgraded",
            Self::IncidentsResolved => "incidents_resolved",
            Self::RushesSucceeded => "rushes_succeeded",
            Self::LevelUps => "level_ups",
            Self::Arrivals => "arrivals",
            Self::AptitudePoints => "aptitude_points",
            Self::MedkitsUsed => "medkits_used",
            Self::Revives => "revives",
            Self::ItemsCrafted => "items_crafted",
            Self::ItemsScrapped => "items_scrapped",
            Self::ExploreRounds => "explore_rounds",
            Self::EnemiesDefeated => "enemies_defeated",
            Self::QuestsCompleted => "quests_completed",
            Self::CratesOpened => "crates_opened",
            Self::VisitorsCaught => "visitors_caught",
        }
    }

    /// The kind of this name.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.name() == name)
    }
}

/// The key of a counter: a kind, possibly with what it is limited to
/// (`rooms_built`, `rooms_built:base:kitchen`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct StatKey(String);

impl StatKey {
    /// The key of `kind`, limited to `detail` if given.
    #[must_use]
    pub fn new(kind: StatKind, detail: Option<&str>) -> Self {
        Self(match detail {
            Some(detail) => format!("{}:{detail}", kind.name()),
            None => kind.name().to_owned(),
        })
    }

    /// The key of this text, taken as it is (the counters build them in a buffer).
    pub(crate) fn from_text(text: &str) -> Self {
        Self(text.to_owned())
    }

    /// Text of the key.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for StatKey {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for StatKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
