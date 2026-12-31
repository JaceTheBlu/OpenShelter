//! A room of the shelter: an instance of a room type, 1 to 3 modules wide (GAME_RULES § 1).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::ids::{ContentId, ResidentId, RoomId};
use crate::model::Cell;
use crate::units::Ms;

/// Columns of one module (GAME_RULES § 1.1). A structure of the grid, not a content value.
pub const MODULE_COLUMNS: u8 = 3;
/// Most modules of one room (GAME_RULES § 1.1 and § 1.3).
pub const MAX_MODULES: u8 = 3;

/// State of a room (GAME_RULES § 4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomState {
    /// No cycle in progress: a room without production, or a production room whose first
    /// cycle has not started (no resident yet).
    Idle,
    /// A production cycle is in progress: `elapsed` of `cycle` done. `cycle` is the duration
    /// computed at the last step; when it changes, `elapsed` is scaled in proportion.
    Producing {
        /// Time of the cycle already done.
        elapsed: Ms,
        /// Duration of the cycle (GAME_RULES § 4.1).
        cycle: Ms,
    },
    /// The cycle is over: the production waits for the collection (GAME_RULES § 4.3).
    Ready,
}

/// A room of the shelter (the entrance included).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Room {
    pub(crate) id: RoomId,
    pub(crate) def: ContentId,
    pub(crate) floor: u8,
    /// Leftmost column.
    pub(crate) column: u8,
    pub(crate) modules: u8,
    pub(crate) level: u8,
    pub(crate) state: RoomState,
    /// False while the room is disabled by a power shortage (GAME_RULES § 2.4).
    pub(crate) powered: bool,
    pub(crate) residents: BTreeSet<ResidentId>,
    /// Game times of the recent rushes, oldest first (GAME_RULES § 4.4). Older ones are
    /// dropped at the next rush.
    pub(crate) rushes: Vec<Ms>,
    /// Theme shown (GAME_RULES § 10.7); `None`: the plain look.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) theme: Option<ContentId>,
}

impl Room {
    /// Theme shown, if any (GAME_RULES § 10.7).
    #[must_use]
    pub const fn theme(&self) -> Option<&ContentId> {
        self.theme.as_ref()
    }

    /// New empty room of 1 module, at level 1.
    pub(crate) const fn new(id: RoomId, def: ContentId, column: u8, floor: u8) -> Self {
        Self {
            id,
            def,
            floor,
            column,
            modules: 1,
            level: 1,
            state: RoomState::Idle,
            powered: true,
            residents: BTreeSet::new(),
            rushes: Vec::new(),
            theme: None,
        }
    }

    /// Identifier.
    #[must_use]
    pub const fn id(&self) -> RoomId {
        self.id
    }

    /// Identifier of the room type.
    #[must_use]
    pub const fn def(&self) -> &ContentId {
        &self.def
    }

    /// Floor.
    #[must_use]
    pub const fn floor(&self) -> u8 {
        self.floor
    }

    /// Leftmost column.
    #[must_use]
    pub const fn column(&self) -> u8 {
        self.column
    }

    /// Number of modules (1 to 3).
    #[must_use]
    pub const fn modules(&self) -> u8 {
        self.modules
    }

    /// Width in columns: [`MODULE_COLUMNS`] per module.
    #[must_use]
    pub const fn width(&self) -> u8 {
        self.modules.saturating_mul(MODULE_COLUMNS)
    }

    /// Cells covered by the room, left to right.
    pub fn cells(&self) -> impl Iterator<Item = Cell> + use<> {
        let (column, floor) = (self.column, self.floor);
        (0..self.width())
            .filter_map(move |offset| Some(Cell::new(column.checked_add(offset)?, floor)))
    }

    /// Level (1 to 3).
    #[must_use]
    pub const fn level(&self) -> u8 {
        self.level
    }

    /// State.
    #[must_use]
    pub const fn state(&self) -> RoomState {
        self.state
    }

    /// False while the room is disabled by a power shortage: it neither produces nor
    /// consumes (GAME_RULES § 2.4).
    #[must_use]
    pub const fn is_powered(&self) -> bool {
        self.powered
    }

    /// Game times of the rushes kept for the heat (GAME_RULES § 4.4), oldest first. Some
    /// may be older than the window: see `queries::rush_fail_chance`.
    #[must_use]
    pub fn rushes(&self) -> &[Ms] {
        &self.rushes
    }

    /// Residents assigned to the room, by identifier.
    #[must_use]
    pub const fn residents(&self) -> &BTreeSet<ResidentId> {
        &self.residents
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::id;

    #[test]
    fn new_room_has_one_module_at_level_one() {
        let room = Room::new(RoomId(4), id("test:generator"), 6, 2);
        assert_eq!(room.modules(), 1);
        assert_eq!(room.width(), 3);
        assert_eq!(room.level(), 1);
        assert_eq!(room.state(), RoomState::Idle);
        assert!(room.residents().is_empty());
        assert!(room.is_powered());
        assert_eq!((room.column(), room.floor()), (6, 2));
    }
}
