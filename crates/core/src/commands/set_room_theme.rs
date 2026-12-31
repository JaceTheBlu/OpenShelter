//! `SetRoomTheme`: changes how a room looks (GAME_RULES § 10.7). No effect on the rules.

use crate::data::Registry;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::{ContentId, RoomId};
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order (§ 10.9): the room, the theme, owned, made for this room type.
/// Taking a theme off (`None`) only needs the room.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    room: RoomId,
    theme: Option<&ContentId>,
) -> Result<(), CommandError> {
    let Some(instance) = state.room(room) else {
        return Err(CommandError::UnknownRoom { room });
    };
    let Some(theme) = theme else {
        return Ok(());
    };
    let Some(def) = registry.theme(theme) else {
        let theme = theme.clone();
        return Err(CommandError::UnknownTheme { theme });
    };
    let theme = def.id.clone();
    if !state.owns_theme(&theme) {
        return Err(CommandError::ThemeNotOwned { theme });
    }
    if !def.rooms.contains_key(instance.def()) {
        return Err(CommandError::ThemeNotApplicable { room, theme });
    }
    Ok(())
}

/// Sets the theme and reports it.
pub(crate) fn execute(ctx: &mut TickContext<'_>, room: RoomId, theme: Option<ContentId>) {
    let theme = theme.and_then(|id| ctx.registry.theme(&id).map(|def| def.id.clone()));
    let Some(instance) = ctx.state.rooms.get_mut(&room) else {
        return;
    };
    instance.theme.clone_from(&theme);
    ctx.events.push(SimEvent::RoomThemeChanged { room, theme });
}

#[cfg(test)]
mod tests {
    use crate::Command;
    use crate::error::CommandError;
    use crate::events::SimEvent;
    use crate::ids::{ContentId, RoomId};
    use crate::model::Room;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_registry, fixture_sim, id, units};
    use crate::units::Ms;

    const DORMITORY: RoomId = RoomId(9);

    /// New game with a dormitory (room 9) on columns 4 to 6.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_equipment");
        build(&mut sim, "test:dormitory", 4);
        sim.drain_events();
        sim
    }

    fn build(sim: &mut Simulation, def: &str, column: u8) {
        sim.apply(Command::BuildRoom {
            def: id(def),
            floor: 0,
            column,
        })
        .unwrap();
    }

    fn set(sim: &mut Simulation, room: RoomId, theme: Option<&str>) -> Result<(), CommandError> {
        let theme = theme.map(id);
        sim.apply(Command::SetRoomTheme { room, theme })
    }

    fn own(sim: &mut Simulation) {
        sim.state_mut().themes_owned.insert(id("test:calm"));
    }

    fn theme_of(sim: &Simulation, room: RoomId) -> Option<ContentId> {
        sim.state().room(room).and_then(Room::theme).cloned()
    }

    #[test]
    fn a_theme_is_set_and_taken_off() {
        let mut sim = sim();
        own(&mut sim);
        set(&mut sim, DORMITORY, Some("test:calm")).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomThemeChanged {
                room: DORMITORY,
                theme: Some(id("test:calm"))
            }]
        );
        assert_eq!(theme_of(&sim, DORMITORY), Some(id("test:calm")));
        set(&mut sim, DORMITORY, None).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::RoomThemeChanged {
                room: DORMITORY,
                theme: None
            }]
        );
        assert_eq!(theme_of(&sim, DORMITORY), None);
    }

    #[test]
    fn refusals_follow_the_order_of_the_table() {
        let mut sim = sim();
        let nowhere = RoomId(99);
        assert_eq!(
            set(&mut sim, nowhere, Some("test:none")),
            Err(CommandError::UnknownRoom { room: nowhere })
        );
        assert_eq!(
            set(&mut sim, DORMITORY, Some("test:none")),
            Err(CommandError::UnknownTheme {
                theme: id("test:none")
            })
        );
        let theme = id("test:calm");
        assert_eq!(
            set(&mut sim, DORMITORY, Some("test:calm")),
            Err(CommandError::ThemeNotOwned {
                theme: theme.clone()
            })
        );
        own(&mut sim);
        let entrance = RoomId(1);
        assert_eq!(
            set(&mut sim, entrance, Some("test:calm")),
            Err(CommandError::ThemeNotApplicable {
                room: entrance,
                theme
            })
        );
    }

    #[test]
    fn the_kept_room_of_a_merge_keeps_its_theme() {
        let mut sim = sim();
        own(&mut sim);
        set(&mut sim, DORMITORY, Some("test:calm")).unwrap();
        build(&mut sim, "test:dormitory", 7);
        assert_eq!(sim.state().room(DORMITORY).map(Room::modules), Some(2));
        assert_eq!(theme_of(&sim, DORMITORY), Some(id("test:calm")));
    }

    #[test]
    fn a_theme_changes_no_rule() {
        let mut plain = sim();
        let mut themed = sim();
        for sim in [&mut plain, &mut themed] {
            own(sim);
            sim.apply(Command::TestAdjustStock {
                resource: id("test:cells"),
                amount: units(1),
            })
            .unwrap();
        }
        set(&mut themed, DORMITORY, Some("test:calm")).unwrap();
        for sim in [&mut plain, &mut themed] {
            sim.advance(Ms::from_seconds(3_600));
        }
        assert_ne!(themed.state().hash(), plain.state().hash());
        themed.state_mut().rooms.get_mut(&DORMITORY).unwrap().theme = None;
        assert_eq!(themed.state().hash(), plain.state().hash());
        assert_eq!(themed.rng(), plain.rng());
    }

    #[test]
    fn a_loaded_game_keeps_its_themes() {
        let mut sim = sim();
        own(&mut sim);
        set(&mut sim, DORMITORY, Some("test:calm")).unwrap();
        let registry = fixture_registry("test_equipment");
        let loaded = Simulation::from_save(registry, sim.to_save()).unwrap();
        assert_eq!(loaded.state(), sim.state());
    }
}
