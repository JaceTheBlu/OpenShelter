//! Consumption of food, water and power, and the power shortage (GAME_RULES § 2.3, § 2.4).
//!
//! Hourly rates are spread over the steps with [`share_of_hour`]. When the power stock is
//! at 0, rooms are disabled one by one, farthest from a generator first, until the power
//! consumed is at most the power produced; they are enabled again, nearest first, once the
//! stock is above 5 % of its capacity.

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::model::{Room, RoomState};
use crate::state::GameState;
use crate::systems::modes;
use crate::systems::production;
use crate::systems::steady::{PowerSum, SteadyRoom};
use crate::systems::{HOUR, TickContext, share_of_hour};
use crate::units::{Bp, Milli};

/// Share of the power capacity above which disabled rooms are enabled again: 5 %
/// (GAME_RULES § 2.4).
const RESTORE_THRESHOLD: Bp = Bp::from_bp(500);

/// Consumes the resources of one step, then disables or enables rooms by the power stock.
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let registry = ctx.registry;
    let rules = registry.rules();
    let now = ctx.state.time;
    // Only the residents inside eat and drink (GAME_RULES § 11.0).
    let present = ctx
        .state
        .population()
        .saturating_sub(ctx.state.away_count());
    let population = i64::from(present);
    let more = modes::of(ctx.state, registry).consumption;
    let food = (rules.food_per_resident_per_hour * population).scale_bp(more);
    let water = (rules.water_per_resident_per_hour * population).scale_bp(more);
    let (power, any_disabled) = match ctx.steady.as_deref_mut() {
        // Offline the sum is kept from one step to the next.
        Some(steady) => {
            let sum = match steady.power {
                Some(sum) => sum,
                None => power_sum(ctx.state, &steady.rooms),
            };
            steady.power = Some(sum);
            (sum.need, sum.any_disabled)
        }
        None => (power_consumption(ctx.state, registry), true),
    };
    consume(
        ctx.state,
        &rules.food_resource,
        share_of_hour(food, now, ctx.step),
    );
    consume(
        ctx.state,
        &rules.water_resource,
        share_of_hour(water, now, ctx.step),
    );
    consume(
        ctx.state,
        &rules.power_resource,
        share_of_hour(power, now, ctx.step),
    );
    let stock = ctx.state.stock(&rules.power_resource);
    if stock == Milli::ZERO {
        shed(ctx);
    } else if any_disabled && is_above_restore_threshold(ctx.state, &rules.power_resource, stock) {
        restore(ctx);
    } else {
        return;
    }
    // Rooms may have been enabled or disabled.
    if let Some(steady) = ctx.steady.as_deref_mut() {
        steady.power = None;
    }
}

/// [`PowerSum`] of the rooms, `kept` being what is known of each of them.
fn power_sum(state: &GameState, kept: &[SteadyRoom]) -> PowerSum {
    let mut sum = PowerSum {
        need: Milli::ZERO,
        any_disabled: false,
    };
    for (room, kept) in state.rooms().zip(kept) {
        if room.is_powered() {
            sum.need += kept.facts.power_need;
        } else {
            sum.any_disabled = true;
        }
    }
    sum
}

/// Removes `amount` from the stock of `resource`, never below 0.
fn consume(state: &mut GameState, resource: &ContentId, amount: Milli) {
    if amount == Milli::ZERO {
        return;
    }
    // The identifier is copied for a new stock only, not at each step.
    if let Some(stock) = state.stocks.get_mut(resource) {
        *stock = (*stock - amount).max(Milli::ZERO);
    } else {
        state.stocks.insert(resource.clone(), Milli::ZERO);
    }
}

/// Power consumed per hour (GAME_RULES § 2.3): `power_per_hour(level) × modules` of every
/// room that is not disabled.
pub(crate) fn power_consumption(state: &GameState, registry: &Registry) -> Milli {
    state
        .rooms()
        .filter(|room| room.is_powered())
        .map(|room| power_need(registry, room))
        .fold(Milli::ZERO, |total, need| total + need)
}

/// Power produced per hour: `output(level) × modules × 1 h / cycle` of every enabled power
/// room whose cycle runs (with residents, not ready, not paused by an incident), rounded
/// down.
pub(crate) fn power_production(state: &GameState, registry: &Registry) -> Milli {
    let power = &registry.rules().power_resource;
    let mut total = Milli::ZERO;
    for room in state.rooms() {
        let running = room.is_powered()
            && !room.residents().is_empty()
            && room.state() != RoomState::Ready
            && !production::is_blocked_by_incident(state, registry, room.id());
        let Some(production) = registry
            .room(room.def())
            .and_then(|d| d.production.as_ref())
        else {
            continue;
        };
        let Some(output) = production.output_of(power).filter(|_| running) else {
            continue;
        };
        let Some(cycle) = production::current_cycle(state, registry, room) else {
            continue;
        };
        let output = output.get(room.level()).copied().unwrap_or_default();
        let per_cycle = i128::from((output * i64::from(room.modules())).as_millis());
        let per_hour = (per_cycle * i128::from(HOUR.as_millis()))
            .checked_div(i128::from(cycle.as_millis()))
            .unwrap_or(0);
        total += Milli::from_millis(i64::try_from(per_hour).unwrap_or(i64::MAX));
    }
    total
}

/// Power needed per hour by `room` when enabled.
pub(crate) fn power_need(registry: &Registry, room: &Room) -> Milli {
    let Some(def) = registry.room(room.def()) else {
        return Milli::ZERO;
    };
    let per_module = def.power_per_hour.get(room.level()).copied();
    per_module.unwrap_or_default() * i64::from(room.modules())
}

/// True if `stock` is above 5 % of the capacity of `power` (above 0 if it is unlimited).
fn is_above_restore_threshold(state: &GameState, power: &ContentId, stock: Milli) -> bool {
    let threshold = state
        .storage_capacity(power)
        .map_or(Milli::ZERO, |capacity| capacity.scale_bp(RESTORE_THRESHOLD));
    stock > threshold
}

/// Disables rooms, farthest from a generator first (ties: newest first), until the power
/// consumed is at most the power produced. Rooms that need no power and the rooms that
/// produce power are left alone: disabled, their cycle would never end and the power would
/// never come back.
fn shed(ctx: &mut TickContext<'_>) {
    enable_power_rooms(ctx);
    while power_consumption(ctx.state, ctx.registry) > power_production(ctx.state, ctx.registry) {
        let Some(room) = farthest_consumer(ctx.state, ctx.registry) else {
            return;
        };
        if let Some(instance) = ctx.state.rooms.get_mut(&room) {
            instance.powered = false;
        }
        ctx.events.push(SimEvent::RoomDisabled { room });
    }
}

/// Enabled room that needs power, with the greatest distance to a generator (a room that
/// reaches none is the farthest), then the greatest identifier.
fn farthest_consumer(state: &GameState, registry: &Registry) -> Option<RoomId> {
    state
        .rooms()
        .filter(|room| room.is_powered() && power_need(registry, room) > Milli::ZERO)
        .filter(|room| !produces_power(registry, room))
        .max_by_key(|room| (distance(state, room.id()), room.id()))
        .map(Room::id)
}

/// True if the type of `room` produces power.
fn produces_power(registry: &Registry, room: &Room) -> bool {
    registry
        .room(room.def())
        .and_then(|def| def.production.as_ref())
        .is_some_and(|production| {
            production
                .output_of(&registry.rules().power_resource)
                .is_some()
        })
}

/// Enables the disabled power rooms (a save made before they were left alone).
fn enable_power_rooms(ctx: &mut TickContext<'_>) {
    let disabled: Vec<RoomId> = ctx
        .state
        .rooms()
        .filter(|room| !room.is_powered() && produces_power(ctx.registry, room))
        .map(Room::id)
        .collect();
    for room in disabled {
        if let Some(instance) = ctx.state.rooms.get_mut(&room) {
            instance.powered = true;
        }
        ctx.events.push(SimEvent::RoomEnabled { room });
    }
}

/// Distance to a generator, `u32::MAX` if the room reaches none.
fn distance(state: &GameState, room: RoomId) -> u32 {
    state.generator_distance(room).unwrap_or(u32::MAX)
}

/// Enables every disabled room, in the reverse order of [`shed`]: nearest first.
fn restore(ctx: &mut TickContext<'_>) {
    let mut disabled: Vec<RoomId> = ctx
        .state
        .rooms()
        .filter(|room| !room.is_powered())
        .map(Room::id)
        .collect();
    disabled.sort_by_key(|room| (distance(ctx.state, *room), *room));
    for room in disabled {
        if let Some(instance) = ctx.state.rooms.get_mut(&room) {
            instance.powered = true;
        }
        ctx.events.push(SimEvent::RoomEnabled { room });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::ResidentId;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};
    use crate::units::Ms;

    fn build(sim: &mut Simulation, def: &str, column: u8, floor: u8) {
        let def = id(def);
        sim.apply(Command::BuildRoom { def, floor, column })
            .unwrap();
    }

    fn elevator(sim: &mut Simulation, floor: u8) {
        sim.apply(Command::BuildElevator { floor, column: 3 })
            .unwrap();
    }

    /// Shelter of 3 floors, cells 1 000 − 100 − 100 − 50 − 100 − 50 − 100 = 500:
    /// floor 0: entrance (1, columns 0 to 2), elevator (2, column 3), generator (9, 4 to 6),
    /// kitchen (10, 7 to 9); floor 1: elevator (11), water plant (12, 4 to 6);
    /// floor 2: elevator (13), dormitory (14, 4 to 6). Nobody works.
    fn three_floors() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, "test:generator", 4, 0);
        build(&mut sim, "test:kitchen", 7, 0);
        elevator(&mut sim, 1);
        build(&mut sim, "test:water_plant", 4, 1);
        elevator(&mut sim, 2);
        build(&mut sim, "test:dormitory", 4, 2);
        sim.drain_events();
        sim
    }

    fn set_power(sim: &mut Simulation, amount: Milli) {
        sim.state_mut().stocks.insert(id("test:power"), amount);
    }

    #[test]
    fn residents_eat_and_drink_their_hourly_rate() {
        let mut sim = fixture_sim("test_minimal");
        sim.advance(HOUR);
        // 6 residents × 3 per hour = 18: 50 − 18 = 32 food and water.
        assert_eq!(sim.state().stock(&id("test:food")), units(32));
        assert_eq!(sim.state().stock(&id("test:water")), units(32));
        // The entrance needs no power.
        assert_eq!(sim.state().stock(&id("test:power")), units(50));
    }

    #[test]
    fn rooms_consume_power_by_level_and_module() {
        let mut sim = three_floors();
        // Generator 3 + kitchen 3 + water plant 3 + dormitory 2 = 11 per hour.
        let consumption = power_consumption(sim.state(), sim.registry());
        assert_eq!(consumption, units(11));
        sim.advance(HOUR);
        // 50 − 11 = 39.
        assert_eq!(sim.state().stock(&id("test:power")), units(39));
        // A room of 2 modules at level 2: 4 × 2 = 8 instead of 3 for the kitchen.
        let kitchen = sim.state_mut().rooms.get_mut(&RoomId(10)).unwrap();
        kitchen.level = 2;
        kitchen.modules = 2;
        let consumption = power_consumption(sim.state(), sim.registry());
        assert_eq!(consumption, units(16));
    }

    #[test]
    fn stocks_never_go_below_zero() {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut()
            .stocks
            .insert(id("test:food"), Milli::from_millis(3));
        sim.advance(Ms::from_seconds(60));
        assert_eq!(sim.state().stock(&id("test:food")), Milli::ZERO);
    }

    #[test]
    fn distances_to_the_generator_follow_the_shelter() {
        let sim = three_floors();
        // From the generator cells (4 to 6 of floor 0): kitchen cell 7 at 1; elevator 3 at
        // 1, entrance cell 2 at 2; elevator of floor 1 at 2, water plant cell 4 at 3;
        // elevator of floor 2 at 3, dormitory cell 4 at 4.
        let distances: Vec<_> = [9, 10, 1, 12, 14]
            .into_iter()
            .map(|room| sim.state().generator_distance(RoomId(room)))
            .collect();
        assert_eq!(distances, [Some(0), Some(1), Some(2), Some(3), Some(4)]);
    }

    #[test]
    fn power_shortage_disables_the_farthest_rooms_first() {
        let mut sim = three_floors();
        set_power(&mut sim, Milli::ZERO);
        sim.advance(Ms::from_millis(100));
        // Nothing produces power: every room that needs some is disabled, farthest first.
        // The entrance needs none and stays enabled, as does the generator (9).
        let disabled: Vec<_> = sim.drain_events();
        assert_eq!(
            disabled,
            [14, 12, 10].map(|room| SimEvent::RoomDisabled { room: RoomId(room) })
        );
        assert!(sim.state().room(RoomId(1)).unwrap().is_powered());
        assert!(sim.state().room(RoomId(9)).unwrap().is_powered());
        // Only the generator still consumes.
        assert_eq!(power_consumption(sim.state(), sim.registry()), units(3));
        // Disabled rooms consume nothing.
        sim.advance(HOUR);
        assert_eq!(sim.state().stock(&id("test:power")), Milli::ZERO);
        assert_eq!(sim.drain_events(), []);
    }

    #[test]
    fn a_shelter_without_power_comes_back_with_its_next_collection() {
        let mut sim = three_floors();
        set_power(&mut sim, Milli::ZERO);
        sim.advance(Ms::from_millis(100));
        // A generator disabled by an older version is enabled again.
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().powered = false;
        sim.drain_events();
        sim.advance(Ms::from_millis(100));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomEnabled { room: RoomId(9) }]
        );
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        sim.advance(HOUR);
        sim.apply(Command::Collect { room: RoomId(9) }).unwrap();
        sim.advance(Ms::from_millis(100));
        assert!(sim.state().rooms().all(Room::is_powered));
    }

    #[test]
    fn rooms_stay_enabled_while_the_production_covers_the_consumption() {
        let mut sim = three_floors();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        sim.drain_events();
        set_power(&mut sim, Milli::ZERO);
        sim.advance(Ms::from_millis(100));
        // The generator produces far more than 11 per hour: nothing is disabled.
        assert!(power_production(sim.state(), sim.registry()) > units(11));
        assert_eq!(sim.drain_events(), []);
    }

    #[test]
    fn power_production_is_the_hourly_output_of_the_running_generators() {
        let mut sim = three_floors();
        let resident = sim.state_mut().residents.get_mut(&ResidentId(3)).unwrap();
        resident.aptitudes.insert(id("test:vigor"), 1);
        resident.morale = 50;
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(9)),
        })
        .unwrap();
        // Cycle 28 038 ms (vigor 1, morale 50), output 10 per cycle:
        // 10 000 × 3 600 000 / 28 038 = 1 283 971.75 → 1 283 971 milli-units per hour.
        let production = power_production(sim.state(), sim.registry());
        assert_eq!(production, Milli::from_millis(1_283_971));
        // A ready generator does not produce until it is collected.
        sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap().state = RoomState::Ready;
        assert_eq!(power_production(sim.state(), sim.registry()), Milli::ZERO);
    }

    #[test]
    fn rooms_are_enabled_again_nearest_first_above_five_percent() {
        let mut sim = three_floors();
        set_power(&mut sim, Milli::ZERO);
        sim.advance(Ms::from_millis(100));
        sim.drain_events();
        // Capacity 100: 5 % is 5. At 5, nothing changes (the entrance consumes nothing).
        set_power(&mut sim, units(5));
        sim.advance(Ms::from_millis(100));
        assert_eq!(sim.drain_events(), []);
        // Above 5: every disabled room is enabled, nearest first.
        set_power(&mut sim, Milli::from_millis(5_001));
        sim.advance(Ms::from_millis(100));
        assert_eq!(
            sim.drain_events(),
            [10, 12, 14].map(|room| SimEvent::RoomEnabled { room: RoomId(room) })
        );
        assert!(sim.state().rooms().all(Room::is_powered));
    }

    #[test]
    fn disabled_room_does_not_produce() {
        let mut sim = three_floors();
        sim.apply(Command::AssignResident {
            resident: ResidentId(3),
            room: Some(RoomId(10)),
        })
        .unwrap();
        sim.state_mut().rooms.get_mut(&RoomId(10)).unwrap().powered = false;
        // At 3 of 100 (not above 5 %), the kitchen stays disabled.
        set_power(&mut sim, units(3));
        sim.advance(Ms::from_seconds(120));
        assert_eq!(
            sim.state().room(RoomId(10)).unwrap().state(),
            RoomState::Idle
        );
    }
}
