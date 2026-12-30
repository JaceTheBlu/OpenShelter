//! `BuildElevator`: builds an elevator (GAME_RULES § 1.2 and § 1.4).

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ElevatorId;
use crate::model::{Cell, Elevator, Occupant};
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order: the cell is inside the grid and free, the elevator touches
/// something on its floor or an elevator just above or below, the player can pay.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    column: u8,
    floor: u8,
) -> Result<(), CommandError> {
    check_placement(state, column, floor)?;
    queries::check_currency(state, registry, registry.rules().elevator_cost)
}

/// Pays the cost, places the elevator and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, column: u8, floor: u8) {
    let cost = ctx.registry.rules().elevator_cost;
    ctx.state.pay(ctx.registry, cost);
    let id = ElevatorId(ctx.state.next_id());
    ctx.state
        .elevators
        .insert(id, Elevator { id, floor, column });
    ctx.state.rebuild_cache(ctx.registry);
    ctx.events.push(SimEvent::ElevatorBuilt { elevator: id });
}

/// Placement rules 1, 2 and 5 of GAME_RULES § 1.2 for an elevator.
///
/// Rule 5 (a new floor needs an elevator in the same column on the floor above) follows
/// from rule 2: a floor with nothing on it can only be reached by an elevator just above
/// or below, and the floor below an empty floor is empty too, since everything built
/// touches what was built before, starting from floor 0.
pub(crate) fn check_placement(
    state: &GameState,
    column: u8,
    floor: u8,
) -> Result<(), CommandError> {
    let grid = state.grid();
    let cell = Cell::new(column, floor);
    if !grid.contains(cell) {
        return Err(CommandError::OutOfGrid { column, floor });
    }
    if !grid.is_cell_free(cell) {
        return Err(CommandError::CellOccupied { column, floor });
    }
    let beside = [column.checked_sub(1), column.checked_add(1)]
        .into_iter()
        .flatten()
        .any(|c| grid.occupant(Cell::new(c, floor)).is_some());
    let stacked = [floor.checked_sub(1), floor.checked_add(1)]
        .into_iter()
        .flatten()
        .any(|f| {
            matches!(
                grid.occupant(Cell::new(column, f)),
                Some(Occupant::Elevator(_))
            )
        });
    if beside || stacked {
        Ok(())
    } else {
        Err(CommandError::NotAdjacent { column, floor })
    }
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::ElevatorId;
    use crate::model::{Cell, Occupant};
    use crate::test_support::{fixture_sim, id, units};

    fn elevator(column: u8, floor: u8) -> Command {
        Command::BuildElevator { floor, column }
    }

    #[test]
    fn elevator_below_the_first_one_opens_a_new_floor() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(elevator(3, 1)).unwrap();
        assert_eq!(
            sim.state().grid().occupant(Cell::new(3, 1)),
            Some(Occupant::Elevator(ElevatorId(9)))
        );
        // Cost: elevator_cost 50; 1 000 − 50 = 950.
        assert_eq!(sim.state().stock(&id("test:cells")), units(950));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ElevatorBuilt {
                elevator: ElevatorId(9)
            }]
        );
        // And the next floor down, below the new one.
        sim.apply(elevator(3, 2)).unwrap();
    }

    #[test]
    fn elevator_beside_a_room_is_built() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:generator"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        // Columns 4 to 6 are the generator; column 7 touches it.
        sim.apply(elevator(7, 0)).unwrap();
    }

    #[test]
    fn elevator_that_touches_nothing_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        // Column 5 of floor 0: cells 4 and 6 are free. Column 10 of floor 1: nothing above.
        for (column, floor) in [(5, 0), (10, 1)] {
            let error = sim.apply(elevator(column, floor)).unwrap_err();
            assert_eq!(error, CommandError::NotAdjacent { column, floor });
        }
    }

    #[test]
    fn elevator_on_an_occupied_cell_or_past_the_grid_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(elevator(3, 0)).unwrap_err();
        assert_eq!(
            error,
            CommandError::CellOccupied {
                column: 3,
                floor: 0
            }
        );
        let error = sim.apply(elevator(3, 24)).unwrap_err();
        assert_eq!(
            error,
            CommandError::OutOfGrid {
                column: 3,
                floor: 24
            }
        );
    }

    #[test]
    fn elevator_without_enough_currency_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::TestAdjustStock {
            resource: id("test:cells"),
            amount: units(-960),
        })
        .unwrap();
        // 1 000 − 960 = 40 cells for a cost of 50.
        let error = sim.apply(elevator(3, 1)).unwrap_err();
        assert_eq!(
            error,
            CommandError::NotEnoughCurrency {
                needed: units(50),
                available: units(40)
            }
        );
    }
}
