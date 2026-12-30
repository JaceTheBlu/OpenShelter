//! The grid of the shelter and the index of its occupied cells (GAME_RULES § 1.1).
//!
//! The grid is rebuilt from the rooms and the elevators: it lives in the cache of the state
//! (docs/PERFORMANCE.md § 4), not in the saved game.

use std::collections::{BTreeMap, VecDeque};

use crate::ids::{ElevatorId, RoomId};

/// One cell of the grid: 1 column on 1 floor. Floor 0 is the top one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    /// Floor, from 0 (top).
    pub floor: u8,
    /// Column, from 0 (left).
    pub column: u8,
}

impl Cell {
    /// Cell of `column` on `floor`.
    #[must_use]
    pub const fn new(column: u8, floor: u8) -> Self {
        Self { floor, column }
    }
}

/// What occupies a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Occupant {
    /// A room (the entrance included).
    Room(RoomId),
    /// An elevator.
    Elevator(ElevatorId),
}

/// The grid: its size, from the rules, and the occupant of each occupied cell.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grid {
    columns: u8,
    floors: u8,
    cells: BTreeMap<Cell, Occupant>,
}

impl Grid {
    /// Empty grid of `columns` × `floors` cells.
    pub(crate) const fn new(columns: u8, floors: u8) -> Self {
        Self {
            columns,
            floors,
            cells: BTreeMap::new(),
        }
    }

    /// Number of columns.
    #[must_use]
    pub const fn columns(&self) -> u8 {
        self.columns
    }

    /// Number of floors.
    #[must_use]
    pub const fn floors(&self) -> u8 {
        self.floors
    }

    /// True if `cell` is inside the grid.
    #[must_use]
    pub const fn contains(&self, cell: Cell) -> bool {
        cell.column < self.columns && cell.floor < self.floors
    }

    /// Occupant of `cell`, if any.
    #[must_use]
    pub fn occupant(&self, cell: Cell) -> Option<Occupant> {
        self.cells.get(&cell).copied()
    }

    /// True if `cell` is inside the grid and not occupied.
    #[must_use]
    pub fn is_cell_free(&self, cell: Cell) -> bool {
        self.contains(cell) && !self.cells.contains_key(&cell)
    }

    /// True if the `width` cells from `column` on `floor` are inside the grid and free.
    #[must_use]
    pub fn is_span_free(&self, column: u8, floor: u8, width: u8) -> bool {
        span(column, width).all(|c| c.is_some_and(|c| self.is_cell_free(Cell::new(c, floor))))
    }

    /// Marks the `width` cells from `column` on `floor` as occupied by `occupant`.
    pub(crate) fn occupy(&mut self, column: u8, floor: u8, width: u8, occupant: Occupant) {
        for c in span(column, width).flatten() {
            self.cells.insert(Cell::new(c, floor), occupant);
        }
    }

    /// Distance, in cells walked inside the shelter, from the nearest of `sources` to each
    /// occupied cell reachable from them (breadth-first search). A step goes to the occupied
    /// cell just left or right on the same floor, or up and down between two elevator
    /// cells; a source cell is at distance 0.
    #[must_use]
    pub fn distances_from(&self, sources: impl IntoIterator<Item = Cell>) -> BTreeMap<Cell, u32> {
        let mut distances = BTreeMap::new();
        let mut queue = VecDeque::new();
        for cell in sources {
            if self.cells.contains_key(&cell) && distances.insert(cell, 0).is_none() {
                queue.push_back(cell);
            }
        }
        while let Some(cell) = queue.pop_front() {
            let next = distances
                .get(&cell)
                .map_or(0, |d: &u32| d.saturating_add(1));
            for neighbor in self.walkable_neighbors(cell) {
                if let std::collections::btree_map::Entry::Vacant(entry) = distances.entry(neighbor)
                {
                    entry.insert(next);
                    queue.push_back(neighbor);
                }
            }
        }
        distances
    }

    /// Occupied cells one step away from `cell` (see [`Grid::distances_from`]).
    fn walkable_neighbors(&self, cell: Cell) -> impl Iterator<Item = Cell> + '_ {
        let is_elevator = matches!(self.occupant(cell), Some(Occupant::Elevator(_)));
        let beside = [cell.column.checked_sub(1), cell.column.checked_add(1)]
            .into_iter()
            .flatten()
            .map(move |column| Cell::new(column, cell.floor));
        let stacked = [cell.floor.checked_sub(1), cell.floor.checked_add(1)]
            .into_iter()
            .flatten()
            .filter(move |_| is_elevator)
            .map(move |floor| Cell::new(cell.column, floor))
            .filter(|next| matches!(self.occupant(*next), Some(Occupant::Elevator(_))));
        beside
            .filter(|next| self.cells.contains_key(next))
            .chain(stacked)
    }
}

/// Columns `column` to `column + width - 1`; `None` for a column past `u8::MAX`.
fn span(column: u8, width: u8) -> impl Iterator<Item = Option<u8>> {
    (0..width).map(move |offset| column.checked_add(offset))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_inside_the_grid_are_contained() {
        let grid = Grid::new(27, 24);
        assert!(grid.contains(Cell::new(0, 0)));
        assert!(grid.contains(Cell::new(26, 23)));
        assert!(!grid.contains(Cell::new(27, 0)));
        assert!(!grid.contains(Cell::new(0, 24)));
    }

    #[test]
    fn occupied_cells_are_indexed() {
        let mut grid = Grid::new(27, 24);
        let room = Occupant::Room(RoomId(1));
        grid.occupy(4, 1, 3, room);
        // Columns 4, 5 and 6 of floor 1 are occupied; 3 and 7 are not.
        assert_eq!(grid.occupant(Cell::new(4, 1)), Some(room));
        assert_eq!(grid.occupant(Cell::new(6, 1)), Some(room));
        assert!(grid.is_cell_free(Cell::new(3, 1)));
        assert!(grid.is_cell_free(Cell::new(7, 1)));
        assert!(!grid.is_span_free(2, 1, 3));
        assert!(grid.is_span_free(7, 1, 3));
    }

    #[test]
    fn distances_count_the_cells_walked_through_rooms_and_elevators() {
        let mut grid = Grid::new(27, 24);
        let (a, b) = (Occupant::Room(RoomId(1)), Occupant::Room(RoomId(2)));
        // Floor 0: room a on columns 0 to 2, elevator on 3; floor 1: elevator on 3, room b
        // on 4 to 6. A free cell (column 9 of floor 0) is never reached.
        grid.occupy(0, 0, 3, a);
        grid.occupy(3, 0, 1, Occupant::Elevator(ElevatorId(3)));
        grid.occupy(3, 1, 1, Occupant::Elevator(ElevatorId(4)));
        grid.occupy(4, 1, 3, b);
        let distances = grid.distances_from([Cell::new(0, 0), Cell::new(9, 0)]);
        // 0 → 1 → 2 → elevator (3) → down (4) → 4 (5) → 5 (6) → 6 (7).
        assert_eq!(distances.get(&Cell::new(2, 0)), Some(&2));
        assert_eq!(distances.get(&Cell::new(3, 1)), Some(&4));
        assert_eq!(distances.get(&Cell::new(6, 1)), Some(&7));
        assert_eq!(distances.get(&Cell::new(9, 0)), None);
        // A room touching an elevator from below is not reached through the shaft.
        grid.occupy(0, 2, 3, Occupant::Room(RoomId(5)));
        let distances = grid.distances_from([Cell::new(3, 1)]);
        assert_eq!(distances.get(&Cell::new(3, 2)), None);
        assert_eq!(distances.get(&Cell::new(0, 2)), None);
    }

    #[test]
    fn span_past_the_grid_or_the_integer_range_is_not_free() {
        // Columns 25, 26, 27 with 27 columns: 27 is outside.
        assert!(!Grid::new(27, 24).is_span_free(25, 0, 3));
        assert!(Grid::new(27, 24).is_span_free(24, 0, 3));
        // 254 + 2 overflows `u8`: never free, never a panic.
        assert!(!Grid::new(255, 1).is_span_free(254, 0, 3));
    }
}
