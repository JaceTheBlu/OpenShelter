//! `UpgradeRoom`: raises a room by one level (GAME_RULES § 1.4, § 1.5 and § 5.x).

use crate::data::Registry;
use crate::data::defs::{LEVEL_COUNT, RoomCategory};
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::RoomId;
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order: the room exists, it is not the entrance, it is below the last
/// level, the player can pay `upgrade_cost(next level) × modules`.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    let is_entrance = registry
        .room(instance.def())
        .is_some_and(|def| def.category == RoomCategory::Entrance);
    if is_entrance {
        return Err(CommandError::NotUpgradable { room });
    }
    if usize::from(instance.level()) >= LEVEL_COUNT {
        return Err(CommandError::MaxLevel { room });
    }
    let needed = queries::upgrade_cost(state, registry, room).unwrap_or_default();
    queries::check_currency(state, registry, needed)
}

/// Pays, raises the level, reports it, then merges the room if it now can (§ 1.3).
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId) {
    let cost = queries::upgrade_cost(ctx.state, ctx.registry, room).unwrap_or_default();
    ctx.state.pay(ctx.registry, cost);
    let Some(instance) = ctx.state.rooms.get_mut(&room) else {
        return;
    };
    instance.level = instance.level.saturating_add(1);
    let level = instance.level;
    ctx.state.rebuild_cache(ctx.registry);
    ctx.events.push(SimEvent::RoomUpgraded { room, level });
    super::merge::merge_around(ctx, room);
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::RoomId;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    fn build(sim: &mut Simulation, column: u8) {
        let def = id("test:generator");
        sim.apply(Command::BuildRoom {
            def,
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn upgrade(room: u32) -> Command {
        Command::UpgradeRoom { room: RoomId(room) }
    }

    fn cells(sim: &Simulation) -> crate::units::Milli {
        sim.state().stock(&id("test:cells"))
    }

    fn add_cells(sim: &mut Simulation, amount: i64) {
        let resource = id("test:cells");
        let amount = units(amount);
        sim.apply(Command::TestAdjustStock { resource, amount })
            .unwrap();
    }

    #[test]
    fn upgrade_raises_the_level_and_costs_per_module() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, 4); // 100
        build(&mut sim, 7); // 125, merged into room 9 (2 modules)
        add_cells(&mut sim, 25); // 1 000 − 100 − 125 + 25 = 800
        sim.drain_events();
        sim.apply(upgrade(9)).unwrap();
        // upgrade_cost[2] = 400 per module × 2 modules = 800; 800 − 800 = 0.
        assert_eq!(cells(&sim), units(0));
        assert_eq!(sim.state().room(RoomId(9)).unwrap().level(), 2);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomUpgraded {
                room: RoomId(9),
                level: 2
            }]
        );
    }

    #[test]
    fn room_at_the_last_level_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, 4); // 1 000 − 100 = 900
        add_cells(&mut sim, 1_000); // 1 900
        sim.apply(upgrade(9)).unwrap(); // − 400 = 1 500
        sim.apply(upgrade(9)).unwrap(); // − 1 200 = 300
        assert_eq!(cells(&sim), units(300));
        assert_eq!(sim.state().room(RoomId(9)).unwrap().level(), 3);
        let error = sim.apply(upgrade(9)).unwrap_err();
        assert_eq!(error, CommandError::MaxLevel { room: RoomId(9) });
        assert_eq!(error.code(), "max_level");
    }

    #[test]
    fn entrance_is_not_upgradable() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(upgrade(1)).unwrap_err();
        assert_eq!(error, CommandError::NotUpgradable { room: RoomId(1) });
        assert_eq!(error.code(), "not_upgradable");
    }

    #[test]
    fn upgrade_without_enough_currency_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, 4); // 900
        add_cells(&mut sim, -600); // 300
        let error = sim.apply(upgrade(9)).unwrap_err();
        assert_eq!(
            error,
            CommandError::NotEnoughCurrency {
                needed: units(400),
                available: units(300)
            }
        );
    }

    #[test]
    fn upgrade_to_the_level_of_a_neighbor_merges_them() {
        let mut sim = fixture_sim("test_minimal");
        build(&mut sim, 4); // room 9: 1 000 − 100 = 900
        sim.apply(upgrade(9)).unwrap(); // level 2: 900 − 400 = 500
        build(&mut sim, 7); // room 10, level 1, not merged: 500 − 125 = 375
        assert_eq!(sim.state().rooms().count(), 3);
        add_cells(&mut sim, 100); // 475
        sim.drain_events();
        sim.apply(upgrade(10)).unwrap(); // level 2: 475 − 400 = 75
        assert_eq!(cells(&sim), units(75));
        let merged = sim.state().room(RoomId(9)).unwrap();
        assert_eq!((merged.modules(), merged.level()), (2, 2));
        assert_eq!(
            sim.drain_events(),
            [
                SimEvent::RoomUpgraded {
                    room: RoomId(10),
                    level: 2
                },
                SimEvent::RoomMerged {
                    room: RoomId(9),
                    absorbed: RoomId(10)
                },
            ]
        );
    }

    #[test]
    fn unknown_room_is_refused() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(upgrade(99)).unwrap_err();
        assert_eq!(error, CommandError::UnknownRoom { room: RoomId(99) });
        assert_eq!(error.code(), "unknown_room");
    }
}
