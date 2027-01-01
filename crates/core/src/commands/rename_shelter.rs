//! `RenameShelter`: gives the shelter another name (GAME_RULES § 14.1).

use crate::commands::rename_resident::is_valid;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks that `name` is a valid name of shelter: the rule of the names of the residents
/// ([`is_valid`]).
pub(crate) fn validate(_state: &GameState, name: &str) -> Result<(), CommandError> {
    if is_valid(name) {
        Ok(())
    } else {
        Err(CommandError::InvalidShelterName)
    }
}

/// Stores the trimmed name.
pub(crate) fn execute(ctx: &mut TickContext<'_>, name: &str) {
    name.trim().clone_into(&mut ctx.state.shelter_name);
    ctx.events.push(SimEvent::ShelterRenamed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::MAX_NAME_CHARS;
    use crate::test_support::fixture_sim;
    use crate::{Command, NewGameOptions, Simulation};

    fn rename(name: &str) -> Command {
        Command::RenameShelter {
            name: name.to_owned(),
        }
    }

    #[test]
    fn a_name_is_trimmed_and_kept() {
        let mut sim = fixture_sim("test_minimal");
        sim.apply(rename("  Les Glycines  ")).unwrap();
        assert_eq!(sim.state().shelter_name(), "Les Glycines");
        assert_eq!(sim.drain_events(), [SimEvent::ShelterRenamed]);
    }

    #[test]
    fn an_empty_long_or_control_name_is_refused_and_changes_nothing() {
        let mut sim = fixture_sim("test_minimal");
        let before = sim.state().hash();
        let long = "a".repeat(MAX_NAME_CHARS + 1);
        for name in ["", "   ", long.as_str(), "a\nb"] {
            let error = sim.apply(rename(name)).unwrap_err();
            assert_eq!(error.code(), "invalid_shelter_name", "{name:?}");
        }
        assert_eq!(sim.state().hash(), before);
        sim.apply(rename(&"é".repeat(MAX_NAME_CHARS))).unwrap();
    }

    #[test]
    fn a_new_game_takes_the_given_name_or_refuses_a_bad_one() {
        let registry = crate::test_support::fixture_registry("test_minimal");
        let named = |name: &str| {
            let options = NewGameOptions {
                name: Some(name.to_owned()),
                ..NewGameOptions::default()
            };
            Simulation::new_game(registry.clone(), 1, options)
        };
        assert_eq!(named(" Abri ").unwrap().state().shelter_name(), "Abri");
        assert!(named("  ").is_err());
    }

    #[test]
    fn without_a_name_the_seed_chooses_one_of_the_packs() {
        let registry = crate::test_support::fixture_registry("test_minimal");
        let names = &registry.names().shelters;
        assert_eq!(names.len(), 3);
        for seed in 0..4 {
            let sim = Simulation::new_game(registry.clone(), seed, NewGameOptions::default());
            let expected = &names[usize::try_from(seed).unwrap() % names.len()];
            assert_eq!(sim.unwrap().state().shelter_name(), expected);
        }
    }
}
