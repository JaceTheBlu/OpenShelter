//! `Command`: the actions of the player (docs/ARCHITECTURE.md § 3.4).
//!
//! Each variant has its module with `validate` (reads only) and `execute` (assumes
//! `validate` passed). A refused command changes nothing. The gameplay commands arrive
//! with their tasks (phase 1); until then only a test command exists, behind the
//! `test-support` feature.

use serde::{Deserialize, Serialize};

use crate::data::Registry;
use crate::error::CommandError;
use crate::state::GameState;
use crate::systems::TickContext;

#[cfg(any(test, feature = "test-support"))]
mod test_adjust_stock;

/// An action of the player, serialized with a `type` field in `snake_case`
/// (`{"type": "build_room", "def": "base:generator", "floor": 2, "column": 4}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    /// Test only: adds `amount` (negative: removes) to the stock of `resource`.
    #[cfg(any(test, feature = "test-support"))]
    TestAdjustStock {
        /// Resource.
        resource: crate::ids::ContentId,
        /// Amount added.
        amount: crate::units::Milli,
    },
}

/// Checks that `command` can be applied to `state`. Changes nothing.
pub(crate) fn validate(
    command: &Command,
    state: &GameState,
    registry: &Registry,
) -> Result<(), CommandError> {
    // Until the gameplay commands exist (phase 1), only the test command reads them.
    let _ = (state, registry);
    match *command {
        #[cfg(any(test, feature = "test-support"))]
        Command::TestAdjustStock { ref resource, .. } => {
            test_adjust_stock::validate(state, registry, resource)
        }
    }
}

/// Applies `command`, which [`validate`] accepted.
// Without the `test-support` feature, `Command` has no variant yet, so clippy sees a value
// that is never consumed; the commands of phase 1 consume it.
#[allow(clippy::needless_pass_by_value)]
pub(crate) fn execute(command: Command, ctx: &mut TickContext<'_>) {
    // Until the gameplay commands exist (phase 1), only the test command uses it.
    let _ = &ctx;
    match command {
        #[cfg(any(test, feature = "test-support"))]
        Command::TestAdjustStock { resource, amount } => {
            test_adjust_stock::execute(ctx, resource, amount);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{id, units};

    #[test]
    fn command_round_trips_with_a_snake_case_type() {
        let command = Command::TestAdjustStock {
            resource: id("test:food"),
            amount: units(-2),
        };
        let json = serde_json::to_string(&command).unwrap();
        assert_eq!(
            json,
            r#"{"type":"test_adjust_stock","resource":"test:food","amount":-2000}"#
        );
        assert_eq!(serde_json::from_str::<Command>(&json).unwrap(), command);
    }

    #[test]
    fn malformed_command_is_refused() {
        for json in [
            r#"{"type":"nothing"}"#,
            r#"{"resource":"test:food","amount":1}"#,
            r#"{"type":"test_adjust_stock","resource":"food","amount":1}"#,
            r#"{"type":"test_adjust_stock","resource":"test:food","amount":1,"x":0}"#,
        ] {
            assert!(serde_json::from_str::<Command>(json).is_err(), "{json}");
        }
    }
}
