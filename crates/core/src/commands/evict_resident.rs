//! `EvictResident`: a resident leaves the shelter for good (GAME_RULES § 9.9).

use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order: the resident exists, it is neither a child nor pregnant
/// (`cannot_evict`).
pub(crate) fn validate(state: &GameState, resident: ResidentId) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if person.is_protected() {
        return Err(CommandError::CannotEvict { resident });
    }
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    Ok(())
}

/// Removes the resident: the bond of its partner and its courtship end. No refund.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId) {
    ctx.state.remove_resident(resident);
    ctx.events.push(SimEvent::ResidentEvicted { resident });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::RoomId;
    use crate::model::{Bond, Courtship, Pregnancy, Stage};
    use crate::test_support::{fixture_sim, id};
    use crate::units::Ms;

    const EVICTED: ResidentId = ResidentId(3);
    const PARTNER: ResidentId = ResidentId(4);

    fn evict(resident: ResidentId) -> Command {
        Command::EvictResident { resident }
    }

    #[test]
    fn an_evicted_resident_leaves_with_its_bond_and_courtship() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(Command::BuildRoom {
            def: id("test:dormitory"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        let room = RoomId(9);
        sim.state_mut().assign(EVICTED, Some(room));
        sim.state_mut().residents.get_mut(&PARTNER).unwrap().bond = Some(Bond {
            partner: EVICTED,
            until: Ms::from_seconds(100),
        });
        sim.state_mut().courtships.insert(
            room,
            Courtship {
                female: EVICTED,
                male: PARTNER,
                progress: 1,
            },
        );
        sim.drain_events();
        sim.apply(evict(EVICTED)).unwrap();
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentEvicted { resident: EVICTED }]
        );
        let state = sim.state();
        assert_eq!(state.resident(EVICTED), None);
        assert_eq!(state.fallen_resident(EVICTED), None);
        assert_eq!(state.population(), 5);
        assert!(state.room(room).unwrap().residents().is_empty());
        assert_eq!(state.courtship(room), None);
        assert_eq!(state.resident(PARTNER).unwrap().bond(), None);
    }

    #[test]
    fn children_and_pregnant_women_cannot_be_evicted() {
        let mut sim = fixture_sim("test_minimal");
        let error = sim.apply(evict(ResidentId(99))).unwrap_err();
        assert_eq!(
            error,
            CommandError::UnknownResident {
                resident: ResidentId(99)
            }
        );
        sim.state_mut().residents.get_mut(&EVICTED).unwrap().stage = Stage::Child {
            grows_at: Ms::from_seconds(100),
        };
        sim.state_mut()
            .residents
            .get_mut(&PARTNER)
            .unwrap()
            .pregnancy = Some(Pregnancy {
            father: EVICTED,
            father_rarity: None,
            due: Ms::from_seconds(100),
            father_pet_bonus: 0,
        });
        let before = sim.state().hash();
        for resident in [EVICTED, PARTNER] {
            let error = sim.apply(evict(resident)).unwrap_err();
            assert_eq!(error, CommandError::CannotEvict { resident });
            assert_eq!(error.code(), "cannot_evict");
        }
        assert_eq!(sim.state().hash(), before);
    }
}
