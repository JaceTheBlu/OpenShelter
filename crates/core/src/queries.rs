//! Read-only queries for the interface (docs/ARCHITECTURE.md § 3.10).
//!
//! The interface never computes a rule itself: it asks these functions.

use crate::commands::{build_elevator, build_room};
use crate::data::Registry;
use crate::error::CommandError;
use crate::ids::ContentId;
use crate::model::Cell;
use crate::state::GameState;
use crate::units::Milli;

/// Cost of the next room of type `def` (GAME_RULES § 1.4):
/// `build_cost_base + build_cost_step × modules of this type already built`.
/// `None` for an unknown room type.
#[must_use]
pub fn build_cost(state: &GameState, registry: &Registry, def: &ContentId) -> Option<Milli> {
    let room = registry.room(def)?;
    let modules: i64 = state
        .rooms()
        .filter(|r| r.def() == def)
        .map(|r| i64::from(r.modules()))
        .sum();
    Some(room.build_cost_base + room.build_cost_step * modules)
}

/// Cost of an elevator (`rules.elevator_cost`, GAME_RULES § 1.4).
#[must_use]
pub fn elevator_cost(registry: &Registry) -> Milli {
    registry.rules().elevator_cost
}

/// Cells where a room of one module can start (leftmost cell), following the placement
/// rules of GAME_RULES § 1.2 (free cells inside the grid, touching something on the floor).
/// The cost and the unlocking are not checked here: see [`build_cost`].
#[must_use]
pub fn room_placements(state: &GameState) -> Vec<Cell> {
    cells(state)
        .filter(|cell| build_room::check_placement(state, cell.column, cell.floor).is_ok())
        .collect()
}

/// Cells where an elevator can be placed (GAME_RULES § 1.2), cost not checked.
#[must_use]
pub fn elevator_placements(state: &GameState) -> Vec<Cell> {
    cells(state)
        .filter(|cell| build_elevator::check_placement(state, cell.column, cell.floor).is_ok())
        .collect()
}

/// Refuses with `NotEnoughCurrency` if the player has less than `needed`.
pub(crate) fn check_currency(
    state: &GameState,
    registry: &Registry,
    needed: Milli,
) -> Result<(), CommandError> {
    let available = state.stock(&registry.rules().currency);
    if available < needed {
        return Err(CommandError::NotEnoughCurrency { needed, available });
    }
    Ok(())
}

/// Every cell of the grid, floor by floor, left to right.
fn cells(state: &GameState) -> impl Iterator<Item = Cell> {
    let grid = state.grid();
    (0..grid.floors()).flat_map(move |floor| (0..grid.columns()).map(move |c| Cell::new(c, floor)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::test_support::{fixture_sim, id, units};

    #[test]
    fn build_cost_counts_the_modules_of_the_type() {
        let mut sim = fixture_sim("test_minimal");
        let generator = id("test:generator");
        // No generator: 100 + 25 × 0 = 100.
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &generator),
            Some(units(100))
        );
        sim.apply(Command::BuildRoom {
            def: generator.clone(),
            floor: 0,
            column: 4,
        })
        .unwrap();
        // One module: 100 + 25 × 1 = 125.
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &generator),
            Some(units(125))
        );
        assert_eq!(
            build_cost(sim.state(), sim.registry(), &id("test:castle")),
            None
        );
        assert_eq!(elevator_cost(sim.registry()), units(50));
    }

    #[test]
    fn room_placements_of_a_new_game_touch_the_first_elevator() {
        let sim = fixture_sim("test_minimal");
        // Only columns 4 to 6 of floor 0 touch something (the elevator of column 3).
        assert_eq!(room_placements(sim.state()), [Cell::new(4, 0)]);
    }

    #[test]
    fn elevator_placements_of_a_new_game() {
        let sim = fixture_sim("test_minimal");
        // Beside the elevator (column 4 of floor 0) and below it (column 3 of floor 1).
        assert_eq!(
            elevator_placements(sim.state()),
            [Cell::new(4, 0), Cell::new(3, 1)]
        );
    }
}
