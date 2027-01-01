//! `SetAppearance`: the hair salon changes the look of a resident (GAME_RULES § 14.2).

use crate::data::Registry;
use crate::data::defs::AppearanceDef;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::model::{Look, Sex};
use crate::queries;
use crate::state::GameState;
use crate::systems::TickContext;

/// True if every index of `look` points into its list, and only a man has a beard.
fn is_possible(appearance: &AppearanceDef, sex: Sex, look: Look) -> bool {
    let male = matches!(sex, Sex::Male);
    let styles = appearance.hair_styles(sex);
    usize::from(look.hair_style) < styles.len()
        && usize::from(look.hair_color) < appearance.hair_colors.len()
        && usize::from(look.outfit_color) < appearance.outfit_colors.len()
        && (male || !look.beard)
}

/// Checks, in this order: the resident, adult, inside, a salon at work, a possible look,
/// different from the current one, the price.
pub(crate) fn validate(
    state: &GameState,
    registry: &Registry,
    resident: ResidentId,
    look: Look,
) -> Result<(), CommandError> {
    let Some(person) = state.resident(resident) else {
        return Err(CommandError::UnknownResident { resident });
    };
    if !person.is_adult() {
        return Err(CommandError::ResidentIsChild { resident });
    }
    if person.away().is_some() {
        return Err(CommandError::ResidentAway { resident });
    }
    let (Some(price), Some(appearance)) =
        (queries::salon_cost(state, registry), registry.appearance())
    else {
        return Err(CommandError::NoSalon);
    };
    if !is_possible(appearance, person.sex(), look) {
        return Err(CommandError::InvalidAppearance);
    }
    if person.look() == look {
        return Err(CommandError::AppearanceUnchanged);
    }
    queries::check_currency(state, registry, price)
}

/// Pays the salon and changes the look.
pub(crate) fn execute(ctx: &mut TickContext<'_>, resident: ResidentId, look: Look) {
    let price = queries::salon_cost(ctx.state, ctx.registry).unwrap_or_default();
    ctx.state.pay(ctx.registry, price);
    let Some(person) = ctx.state.residents.get_mut(&resident) else {
        return;
    };
    person.look = look;
    ctx.events.push(SimEvent::AppearanceChanged {
        resident,
        cells: price,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::ids::RoomId;
    use crate::model::Stage;
    use crate::simulation::Simulation;
    use crate::test_support::{fixture_sim, id, units};

    const RESIDENT: ResidentId = ResidentId(3);

    /// A new game with a salon in column 4 of the ground floor and 1 000 in currency.
    fn sim() -> Simulation {
        let mut sim = fixture_sim("test_minimal");
        sim.state_mut()
            .stocks
            .insert(id("test:cells"), units(1_000));
        sim.state_mut().max_population_reached = 20;
        sim.apply(Command::BuildRoom {
            def: id("test:salon"),
            floor: 0,
            column: 4,
        })
        .unwrap();
        sim.drain_events();
        sim
    }

    fn change(look: Look) -> Command {
        Command::SetAppearance {
            resident: RESIDENT,
            look,
        }
    }

    fn other(sim: &Simulation) -> Look {
        let mut look = sim.state().resident(RESIDENT).unwrap().look();
        look.hair_color = (look.hair_color + 1) % 6;
        look
    }

    fn refusal(sim: &mut Simulation, look: Look) -> &'static str {
        let before = sim.state().hash();
        let error = sim.apply(change(look)).unwrap_err();
        assert_eq!(sim.state().hash(), before);
        error.code()
    }

    #[test]
    fn the_salon_changes_the_look_for_its_price() {
        let mut sim = sim();
        let look = other(&sim);
        let before = sim.state().stock(&id("test:cells"));
        sim.apply(change(look)).unwrap();
        assert_eq!(sim.state().resident(RESIDENT).unwrap().look(), look);
        assert_eq!(sim.state().stock(&id("test:cells")), before - units(40));
        assert_eq!(
            sim.drain_events(),
            [SimEvent::AppearanceChanged {
                resident: RESIDENT,
                cells: units(40)
            }]
        );
    }

    #[test]
    fn without_a_powered_salon_there_is_no_change() {
        let mut sim = fixture_sim("test_minimal");
        let look = other(&sim);
        assert_eq!(refusal(&mut sim, look), "no_salon");
        let mut sim = self::sim();
        let salon = sim.state_mut().rooms.get_mut(&RoomId(9)).unwrap();
        salon.powered = false;
        assert_eq!(refusal(&mut sim, look), "no_salon");
    }

    #[test]
    fn an_impossible_or_unchanged_look_is_refused() {
        let mut sim = sim();
        let now = sim.state().resident(RESIDENT).unwrap().look();
        assert_eq!(refusal(&mut sim, now), "appearance_unchanged");
        let female = sim.state().resident(RESIDENT).unwrap().sex() == Sex::Female;
        for bad in [
            Look {
                hair_style: 200,
                ..now
            },
            Look {
                hair_color: 200,
                ..now
            },
            Look {
                outfit_color: 200,
                ..now
            },
        ] {
            assert_eq!(refusal(&mut sim, bad), "invalid_appearance");
        }
        if female {
            let beard = Look { beard: true, ..now };
            assert_eq!(refusal(&mut sim, beard), "invalid_appearance");
        }
    }

    #[test]
    fn a_child_an_absent_resident_a_stranger_or_an_empty_purse_are_refused() {
        let mut sim = sim();
        let look = other(&sim);
        sim.state_mut().stocks.insert(id("test:cells"), units(39));
        assert_eq!(refusal(&mut sim, look), "not_enough_currency");
        sim.state_mut().residents.get_mut(&RESIDENT).unwrap().stage = Stage::Child {
            grows_at: crate::units::Ms::ZERO,
        };
        assert_eq!(refusal(&mut sim, look), "resident_is_child");
        let stranger = Command::SetAppearance {
            resident: ResidentId(99),
            look,
        };
        assert_eq!(sim.apply(stranger).unwrap_err().code(), "unknown_resident");
    }
}
