//! Instances of a game: the grid, the rooms, the elevators, the residents, the incidents
//! (docs/ARCHITECTURE.md § 4.3).
//!
//! An instance holds the identifier of its definition and its own state; it never copies
//! the values of its definition.

mod calendar;
mod craft;
mod crates;
mod elevator;
mod expedition;
mod fallen;
mod family;
mod grid;
mod incident;
mod item;
mod journal;
mod look;
mod loot;
mod objective;
mod quest;
mod quest_team;
mod resident;
mod robot;
mod room;
mod stat;
mod visitor;

pub use calendar::CalendarDate;
pub use craft::Craft;
pub use crates::CrateSource;
pub use elevator::Elevator;
pub use expedition::{Away, Expedition, ExpeditionPhase};
pub use fallen::{Fallen, FallenPlace};
pub use family::{Bond, Courtship, Pregnancy, Stage};
pub use grid::{Cell, Grid, Occupant};
pub use incident::{Incident, IncidentOrigin, Raid};
pub(crate) use item::Gear;
pub use item::{EquipSlot, Item, ItemSource, ScrapReason};
pub use journal::{EntryKind, Journal, JournalEntry, JournalParams};
pub use look::Look;
pub use loot::{Loot, LootBag};
pub use objective::ObjectiveSlot;
pub use quest::QuestRecord;
pub use quest_team::{Fighter, Foe, QuestCombat, QuestOutcome, QuestPhase, QuestTeam};
pub(crate) use resident::effective_value;
pub use resident::{AptitudeValues, ArrivalSource, Resident, Sex};
pub use robot::{Robot, RobotPhase, RobotPlace};
pub use room::{MAX_MODULES, MODULE_COLUMNS, Room, RoomState};
pub use stat::{StatKey, StatKind};
pub use visitor::Visitor;
