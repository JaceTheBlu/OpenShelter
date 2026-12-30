//! Error types of the core, derived with `thiserror` (docs/CONVENTIONS.md § 3.4).

use thiserror::Error;

/// Error while reading a decimal number from its JSON text (GAME_RULES § 0).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DecimalError {
    /// The text is not a plain decimal number (`12`, `-3`, `0.15`).
    #[error("`{text}` is not a plain decimal number")]
    InvalidSyntax {
        /// Text that was read.
        text: String,
    },
    /// The number has more decimal places than the unit allows.
    #[error("`{text}` has more than {max} decimal places")]
    TooManyDecimals {
        /// Text that was read.
        text: String,
        /// Number of decimal places allowed by the unit.
        max: u32,
    },
    /// The number is negative where only non-negative values make sense.
    #[error("`{text}` is negative")]
    Negative {
        /// Text that was read.
        text: String,
    },
    /// The number does not fit in the unit.
    #[error("`{text}` is out of range")]
    OutOfRange {
        /// Text that was read.
        text: String,
    },
}

/// Error while reading a content identifier (docs/CONVENTIONS.md § 2.4).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IdError {
    /// The identifier does not have the `pack_id:thing_id` shape.
    #[error("`{text}` is not of the form `pack_id:thing_id`")]
    InvalidFormat {
        /// Text that was read.
        text: String,
    },
    /// The pack part is not `[a-z][a-z0-9_]*` with 3 to 32 characters.
    #[error("`{text}` is not a valid pack identifier")]
    InvalidPackId {
        /// Pack part that was read.
        text: String,
    },
    /// The thing part is not `snake_case` ASCII (`[a-z][a-z0-9_]*`).
    #[error("`{text}` is not a valid content identifier")]
    InvalidThingId {
        /// Thing part that was read.
        text: String,
    },
}
