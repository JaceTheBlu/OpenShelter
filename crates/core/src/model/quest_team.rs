//! A team on a quest (GAME_RULES § 11.7).

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, ResidentId, TeamId};
use crate::model::LootBag;
use crate::units::{Bp, Milli, Ms};

/// How a quest team comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestOutcome {
    /// Every room cleared: the rewards are given on arrival.
    Completed,
    /// Turned back: no reward.
    Abandoned,
}

/// One enemy of a quest fight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Foe {
    pub(crate) enemy: ContentId,
    /// Health left, in milli-points.
    pub(crate) health: Milli,
    /// Game time of the next attack.
    pub(crate) next: Ms,
}

impl Foe {
    /// The enemy definition.
    #[must_use]
    pub const fn enemy(&self) -> &ContentId {
        &self.enemy
    }

    /// Health left.
    #[must_use]
    pub const fn health(&self) -> Milli {
        self.health
    }

    /// Game time of the next attack.
    #[must_use]
    pub const fn next_attack(&self) -> Ms {
        self.next
    }
}

/// What a member of a team has in a fight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fighter {
    pub(crate) resident: ResidentId,
    /// Game time of the next attack.
    pub(crate) next: Ms,
    /// Critical gauge, full at 10 000.
    pub(crate) gauge: Bp,
    /// Game time the gauge filled; `None` while it is not full.
    pub(crate) ready_at: Option<Ms>,
    /// Multiplier of the critical attack armed for the next attack.
    pub(crate) armed: Option<Bp>,
}

impl Fighter {
    /// The member.
    #[must_use]
    pub const fn resident(&self) -> ResidentId {
        self.resident
    }

    /// Game time of the next attack.
    #[must_use]
    pub const fn next_attack(&self) -> Ms {
        self.next
    }

    /// Critical gauge, full at 10 000.
    #[must_use]
    pub const fn gauge(&self) -> Bp {
        self.gauge
    }

    /// Game time the gauge filled; `None` while it is not full.
    #[must_use]
    pub const fn ready_at(&self) -> Option<Ms> {
        self.ready_at
    }

    /// Multiplier armed for the next attack.
    #[must_use]
    pub const fn armed(&self) -> Option<Bp> {
        self.armed
    }
}

/// The fight in progress in a quest room.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestCombat {
    /// Index of the quest room.
    pub(crate) room: u32,
    /// Enemies of the room, in order.
    pub(crate) foes: Vec<Foe>,
    /// Game time the fight started.
    pub(crate) since: Ms,
    /// Members in the order of their places.
    pub(crate) fighters: Vec<Fighter>,
    /// Enemy the members aim at, by index; `None`: the first alive.
    pub(crate) target: Option<u32>,
}

impl QuestCombat {
    /// Index of the quest room.
    #[must_use]
    pub const fn room(&self) -> u32 {
        self.room
    }

    /// Enemies of the room, in order, the dead included.
    #[must_use]
    pub fn foes(&self) -> &[Foe] {
        &self.foes
    }

    /// Game time the fight started.
    #[must_use]
    pub const fn since(&self) -> Ms {
        self.since
    }

    /// Members in the order of their places.
    #[must_use]
    pub fn fighters(&self) -> &[Fighter] {
        &self.fighters
    }

    /// Enemy the members aim at; `None`: the first alive.
    #[must_use]
    pub const fn target(&self) -> Option<u32> {
        self.target
    }
}

/// Where a quest team is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum QuestPhase {
    /// On the way to the location.
    Outbound {
        /// Game time of the arrival.
        arrives_at: Ms,
    },
    /// Waiting for a choice.
    Dialogue {
        /// Index of the quest room.
        room: u32,
        /// Game time at which the default option is taken.
        until: Ms,
    },
    /// Fighting.
    Combat(QuestCombat),
    /// Walking to the next quest room.
    Walking {
        /// Index of the room walked to.
        room: u32,
        /// Game time of the arrival there.
        until: Ms,
    },
    /// Coming home.
    Returning {
        /// Game time of the arrival.
        arrives_at: Ms,
        /// Why.
        outcome: QuestOutcome,
    },
}

/// A team on a quest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuestTeam {
    pub(crate) id: TeamId,
    pub(crate) quest: ContentId,
    /// Members in the order of their places, the fallen included.
    pub(crate) members: Vec<ResidentId>,
    /// Medkits left.
    pub(crate) medkits: u32,
    pub(crate) phase: QuestPhase,
    /// Loot of the rooms and dialogues, given on arrival.
    pub(crate) loot: LootBag,
}

impl QuestTeam {
    /// Identifier.
    #[must_use]
    pub const fn id(&self) -> TeamId {
        self.id
    }

    /// The quest.
    #[must_use]
    pub const fn quest(&self) -> &ContentId {
        &self.quest
    }

    /// Members in the order of their places, the fallen included.
    #[must_use]
    pub fn members(&self) -> &[ResidentId] {
        &self.members
    }

    /// Medkits left.
    #[must_use]
    pub const fn medkits(&self) -> u32 {
        self.medkits
    }

    /// Where the team is.
    #[must_use]
    pub const fn phase(&self) -> &QuestPhase {
        &self.phase
    }

    /// What the team carries.
    #[must_use]
    pub const fn loot(&self) -> &LootBag {
        &self.loot
    }
}
