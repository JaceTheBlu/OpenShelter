//! `RenameResident`: gives a resident another name (GAME_RULES § 9.9).

use crate::constants::MAX_NAME_CHARS;
use crate::error::CommandError;
use crate::events::SimEvent;
use crate::ids::ResidentId;
use crate::state::GameState;
use crate::systems::TickContext;

/// Checks, in this order: the resident exists, both names are valid ([`is_valid`]).
pub(crate) fn validate(
    state: &GameState,
    resident: ResidentId,
    first_name: &str,
    last_name: &str,
) -> Result<(), CommandError> {
    if state.resident(resident).is_none() {
        return Err(CommandError::UnknownResident { resident });
    }
    if !is_valid(first_name) || !is_valid(last_name) {
        return Err(CommandError::InvalidName);
    }
    Ok(())
}

/// True if `name`, without its surrounding spaces, has 1 to [`MAX_NAME_CHARS`] characters
/// (Unicode scalar values) and no control character.
pub(crate) fn is_valid(name: &str) -> bool {
    let name = name.trim();
    let length = name.chars().count();
    (1..=MAX_NAME_CHARS).contains(&length) && !name.chars().any(char::is_control)
}

/// Stores the trimmed names.
pub(crate) fn execute(
    ctx: &mut TickContext<'_>,
    resident: ResidentId,
    first_name: &str,
    last_name: &str,
) {
    let Some(person) = ctx.state.residents.get_mut(&resident) else {
        return;
    };
    first_name.trim().clone_into(&mut person.first_name);
    last_name.trim().clone_into(&mut person.last_name);
    ctx.events.push(SimEvent::ResidentRenamed { resident });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;
    use crate::test_support::fixture_sim;

    const RESIDENT: ResidentId = ResidentId(3);

    fn rename(resident: ResidentId, first: &str, last: &str) -> Command {
        Command::RenameResident {
            resident,
            first_name: first.to_owned(),
            last_name: last.to_owned(),
        }
    }

    #[test]
    fn names_are_trimmed_and_may_have_accents() {
        let mut sim = fixture_sim("test_minimal");
        // 24 characters, several of them on two bytes.
        let long = "é".repeat(24);
        sim.apply(rename(RESIDENT, "  Zoé ", &long)).unwrap();
        let person = sim.state().resident(RESIDENT).unwrap();
        assert_eq!(person.first_name(), "Zoé");
        assert_eq!(person.last_name(), long);
        assert_eq!(
            sim.drain_events(),
            [SimEvent::ResidentRenamed { resident: RESIDENT }]
        );
    }

    #[test]
    fn invalid_names_are_refused() {
        let mut sim = fixture_sim("test_minimal");
        let before = sim.state().hash();
        let long = "a".repeat(25);
        for name in ["", "   ", long.as_str(), "Ann\u{7}e", "An\nne"] {
            for command in [
                rename(RESIDENT, name, "Berg"),
                rename(RESIDENT, "Nora", name),
            ] {
                let error = sim.apply(command).unwrap_err();
                assert_eq!(error, CommandError::InvalidName, "{name:?}");
                assert_eq!(error.code(), "invalid_name");
            }
        }
        let error = sim.apply(rename(ResidentId(99), "", "")).unwrap_err();
        assert_eq!(error.code(), "unknown_resident");
        assert_eq!(sim.state().hash(), before);
    }
}
