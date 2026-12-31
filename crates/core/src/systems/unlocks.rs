//! Unlocking of the room types by population (GAME_RULES § 7).
//!
//! A room type is unlocked once the highest population reached
//! (`GameState::max_population_reached`) is at least its `unlock_population`; an unlock is
//! final. This system announces each unlock once, when the highest population goes past
//! the value already announced (`GameState::announced_population`).

use crate::data::Registry;
use crate::events::SimEvent;
use crate::ids::ContentId;
use crate::state::GameState;
use crate::systems::TickContext;

/// Announces the room types unlocked since the last step (`RoomUnlocked`, in the order of
/// their identifiers).
pub(crate) fn tick(ctx: &mut TickContext<'_>) {
    let reached = ctx.state.max_population_reached;
    let announced = ctx.state.announced_population;
    if reached <= announced {
        return;
    }
    for def in ctx.registry.rooms() {
        if announced < def.unlock_population && def.unlock_population <= reached {
            let def = def.id.clone();
            ctx.events.push(SimEvent::RoomUnlocked { def });
        }
    }
    ctx.state.announced_population = reached;
}

/// True if the room type `def` is unlocked (GAME_RULES § 7); `None` for an unknown type.
pub(crate) fn is_unlocked(state: &GameState, registry: &Registry, def: &ContentId) -> Option<bool> {
    let def = registry.room(def)?;
    Some(def.unlock_population <= state.max_population_reached)
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::events::SimEvent;
    use crate::queries;
    use crate::test_support::{fixture_sim, id};
    use crate::units::Ms;

    #[test]
    fn rooms_unlocked_from_the_start_are_not_announced() {
        let mut sim = fixture_sim("test_minimal");
        // Population 6: every type but the storage (10) is unlocked, silently.
        assert_eq!(sim.state().announced_population(), 6);
        sim.advance(Ms::from_seconds(1));
        assert!(
            !sim.drain_events()
                .iter()
                .any(|e| matches!(e, SimEvent::RoomUnlocked { .. }))
        );
        let storage = id("test:storage");
        let unlocked = queries::is_room_unlocked(sim.state(), sim.registry(), &storage);
        assert_eq!(unlocked, Some(false));
        let generator = id("test:generator");
        let unlocked = queries::is_room_unlocked(sim.state(), sim.registry(), &generator);
        assert_eq!(unlocked, Some(true));
        let unknown = queries::is_room_unlocked(sim.state(), sim.registry(), &id("test:x"));
        assert_eq!(unknown, None);
    }

    #[test]
    fn reaching_the_threshold_unlocks_and_announces_once() {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut().max_population_reached = 9;
        sim.advance(Ms::from_millis(100));
        // 9 < 10: nothing yet, but 9 is announced.
        assert_eq!(sim.drain_events(), []);
        assert_eq!(sim.state().announced_population(), 9);
        sim.state_mut().max_population_reached = 10;
        sim.advance(Ms::from_millis(100));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomUnlocked {
                def: id("test:storage")
            }]
        );
        // Announced once; the population going down does not lock it again.
        sim.advance(Ms::from_seconds(10));
        assert_eq!(sim.drain_events(), []);
        sim.apply(Command::BuildRoom {
            def: id("test:storage"),
            floor: 0,
            column: 4,
        })
        .unwrap();
    }
}
