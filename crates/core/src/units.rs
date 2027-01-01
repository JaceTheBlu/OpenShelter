//! Integer units of the simulation: quantities (`Milli`), durations (`Ms`), factors (`Bp`).
//!
//! No floating-point number is used anywhere (GAME_RULES § 0, ADR-004).
//! Every operation saturates or is checked. The inner value is only read in this module.

use std::ops::{Add, AddAssign, Mul, Sub, SubAssign};

use serde::{Deserialize, Serialize};

use crate::error::DecimalError;

/// Milli-units in one unit of quantity.
const MILLI_PER_UNIT: i64 = 1_000;
/// Milliseconds in one second.
const MS_PER_SECOND: u64 = 1_000;
/// Basis points in a factor of 1.0.
const BP_PER_ONE: u32 = 10_000;
/// Decimal places allowed for a quantity or a duration in seconds.
const QUANTITY_DECIMALS: u32 = 3;
/// Decimal places allowed for a fraction.
const FRACTION_DECIMALS: u32 = 4;

/// A quantity in milli-units (1 unit = 1 000).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Milli(i64);

/// A duration or an instant in milliseconds.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Ms(u64);

/// A probability, factor or percentage in basis points (10 000 = 1.0 = 100 %).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Bp(u32);

/// Saturates a wide intermediate result to the `i64` range.
fn saturate_i64(value: i128) -> i64 {
    i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX })
}

/// Saturates a wide intermediate result to the `u64` range.
fn saturate_u64(value: u128) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

impl Milli {
    /// Zero quantity.
    pub const ZERO: Self = Self(0);

    /// Builds a quantity from milli-units.
    #[must_use]
    pub const fn from_millis(millis: i64) -> Self {
        Self(millis)
    }

    /// Builds a quantity from whole units, saturating.
    #[must_use]
    pub const fn from_units(units: i64) -> Self {
        Self(units.saturating_mul(MILLI_PER_UNIT))
    }

    /// Value in milli-units.
    #[must_use]
    pub const fn as_millis(self) -> i64 {
        self.0
    }

    /// Whole units, rounded down (GAME_RULES § 0).
    #[must_use]
    pub const fn whole_units(self) -> i64 {
        self.0.div_euclid(MILLI_PER_UNIT)
    }

    /// Reads a quantity in units from its decimal text (`"2.5"` is 2 500 milli-units).
    ///
    /// At most 3 decimal places. Negative values are accepted.
    ///
    /// # Errors
    /// Returns a [`DecimalError`] if the text is not a plain decimal number, has too many
    /// decimal places or does not fit in an `i64`.
    pub fn parse_units(text: &str) -> Result<Self, DecimalError> {
        let scaled = parse_scaled(text, QUANTITY_DECIMALS, true)?;
        i64::try_from(scaled)
            .map(Self)
            .map_err(|_| DecimalError::OutOfRange {
                text: text.to_owned(),
            })
    }

    /// Multiplies by a factor, rounded down (GAME_RULES § 0), saturating.
    #[must_use]
    pub fn scale_bp(self, factor: Bp) -> Self {
        // 64 bits first: a 128-bit division costs far more, and most products are small.
        if let Some(product) = self.0.checked_mul(i64::from(factor.0)) {
            return Self(product.div_euclid(i64::from(BP_PER_ONE)));
        }
        let product = i128::from(self.0) * i128::from(factor.0);
        Self(saturate_i64(product.div_euclid(i128::from(BP_PER_ONE))))
    }

    /// Adds, or `None` on overflow.
    #[must_use]
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Subtracts, or `None` on overflow.
    #[must_use]
    pub const fn checked_sub(self, other: Self) -> Option<Self> {
        match self.0.checked_sub(other.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

impl Add for Milli {
    type Output = Self;

    /// Saturating addition.
    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl AddAssign for Milli {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for Milli {
    type Output = Self;

    /// Saturating subtraction.
    fn sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

impl SubAssign for Milli {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl Mul<i64> for Milli {
    type Output = Self;

    /// Saturating multiplication by a count.
    fn mul(self, count: i64) -> Self {
        Self(self.0.saturating_mul(count))
    }
}

impl Ms {
    /// Zero duration.
    pub const ZERO: Self = Self(0);

    /// Builds a duration from milliseconds.
    #[must_use]
    pub const fn from_millis(millis: u64) -> Self {
        Self(millis)
    }

    /// Builds a duration from whole seconds, saturating.
    #[must_use]
    pub const fn from_seconds(seconds: u64) -> Self {
        Self(seconds.saturating_mul(MS_PER_SECOND))
    }

    /// Value in milliseconds.
    #[must_use]
    pub const fn as_millis(self) -> u64 {
        self.0
    }

    /// Reads a duration in seconds from its decimal text (`"1.5"` is 1 500 ms).
    ///
    /// At most 3 decimal places. Negative values are refused.
    ///
    /// # Errors
    /// Returns a [`DecimalError`] if the text is not a plain decimal number, is negative,
    /// has too many decimal places or does not fit in a `u64`.
    pub fn parse_seconds(text: &str) -> Result<Self, DecimalError> {
        let scaled = parse_scaled(text, QUANTITY_DECIMALS, false)?;
        u64::try_from(scaled)
            .map(Self)
            .map_err(|_| DecimalError::OutOfRange {
                text: text.to_owned(),
            })
    }

    /// Multiplies by a factor, rounded down (default of GAME_RULES § 0), saturating.
    #[must_use]
    pub fn scale_bp(self, factor: Bp) -> Self {
        if let Some(product) = self.0.checked_mul(u64::from(factor.0)) {
            return Self(product / u64::from(BP_PER_ONE));
        }
        let product = u128::from(self.0) * u128::from(factor.0);
        Self(saturate_u64(product / u128::from(BP_PER_ONE)))
    }

    /// Multiplies by a factor, rounded up to the millisecond, saturating.
    ///
    /// Used for cycle durations (GAME_RULES § 0). The 1 000 ms minimum of a cycle is
    /// applied by the caller, after rounding.
    #[must_use]
    pub fn scale_bp_ceil(self, factor: Bp) -> Self {
        if let Some(product) = self.0.checked_mul(u64::from(factor.0)) {
            return Self(product.div_ceil(u64::from(BP_PER_ONE)));
        }
        let product = u128::from(self.0) * u128::from(factor.0);
        Self(saturate_u64(product.div_ceil(u128::from(BP_PER_ONE))))
    }

    /// Adds, or `None` on overflow.
    #[must_use]
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Subtracts, or `None` if `other` is longer than `self`.
    #[must_use]
    pub const fn checked_sub(self, other: Self) -> Option<Self> {
        match self.0.checked_sub(other.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

impl Add for Ms {
    type Output = Self;

    /// Saturating addition.
    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl AddAssign for Ms {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for Ms {
    type Output = Self;

    /// Saturating subtraction: never below zero.
    fn sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

impl SubAssign for Ms {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl Mul<u64> for Ms {
    type Output = Self;

    /// Saturating multiplication by a count.
    fn mul(self, count: u64) -> Self {
        Self(self.0.saturating_mul(count))
    }
}

impl Bp {
    /// Factor 0 (probability 0 %).
    pub const ZERO: Self = Self(0);
    /// Factor 1.0 (probability 100 %).
    pub const ONE: Self = Self(BP_PER_ONE);

    /// Builds a factor from basis points.
    #[must_use]
    pub const fn from_bp(bp: u32) -> Self {
        Self(bp)
    }

    /// Value in basis points.
    #[must_use]
    pub const fn as_bp(self) -> u32 {
        self.0
    }

    /// Reads a fraction from its decimal text (`"0.15"` is 1 500 bp).
    ///
    /// At most 4 decimal places. Negative values are refused.
    ///
    /// # Errors
    /// Returns a [`DecimalError`] if the text is not a plain decimal number, is negative,
    /// has too many decimal places or does not fit in a `u32`.
    pub fn parse_fraction(text: &str) -> Result<Self, DecimalError> {
        let scaled = parse_scaled(text, FRACTION_DECIMALS, false)?;
        u32::try_from(scaled)
            .map(Self)
            .map_err(|_| DecimalError::OutOfRange {
                text: text.to_owned(),
            })
    }

    /// Product of two factors, rounded down (GAME_RULES § 0), saturating.
    #[must_use]
    pub fn mul_bp(self, other: Self) -> Self {
        let product = u64::from(self.0) * u64::from(other.0);
        Self(u32::try_from(product / u64::from(BP_PER_ONE)).unwrap_or(u32::MAX))
    }
}

impl Add for Bp {
    type Output = Self;

    /// Saturating addition.
    fn add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

impl Sub for Bp {
    type Output = Self;

    /// Saturating subtraction: never below zero.
    fn sub(self, other: Self) -> Self {
        Self(self.0.saturating_sub(other.0))
    }
}

/// Reads a plain decimal number and returns it multiplied by `10^decimals`.
///
/// Accepted syntax: an optional `-` (if `allow_negative`), one or more ASCII digits, then
/// optionally `.` and one to `decimals` digits. Exponents, `+`, spaces and empty parts
/// are refused. No floating-point number is involved.
fn parse_scaled(text: &str, decimals: u32, allow_negative: bool) -> Result<i128, DecimalError> {
    let invalid = || DecimalError::InvalidSyntax {
        text: text.to_owned(),
    };
    let out_of_range = || DecimalError::OutOfRange {
        text: text.to_owned(),
    };
    let (is_negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let (integer, fraction) = match unsigned.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (unsigned, None),
    };
    let fraction = fraction.unwrap_or("");
    let has_bad_fraction = unsigned.contains('.') && fraction.is_empty();
    if !is_digits(integer) || has_bad_fraction || !fraction.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid());
    }
    let fraction_len = u32::try_from(fraction.len()).map_err(|_| out_of_range())?;
    if fraction_len > decimals {
        return Err(DecimalError::TooManyDecimals {
            text: text.to_owned(),
            max: decimals,
        });
    }
    if is_negative && !allow_negative {
        return Err(DecimalError::Negative {
            text: text.to_owned(),
        });
    }
    let mut value: i128 = 0;
    for digit in integer.bytes().chain(fraction.bytes()) {
        value = value
            .checked_mul(10)
            .and_then(|v| v.checked_add(i128::from(digit - b'0')))
            .ok_or_else(out_of_range)?;
    }
    let padding = 10_i128
        .checked_pow(decimals - fraction_len)
        .ok_or_else(out_of_range)?;
    let value = value.checked_mul(padding).ok_or_else(out_of_range)?;
    Ok(if is_negative { -value } else { value })
}

/// True if `text` is a non-empty run of ASCII digits.
fn is_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milli_scale_bp_is_exact_when_divisible() {
        // 10 000 * 1 500 / 10 000 = 1 500
        assert_eq!(
            Milli::from_millis(10_000).scale_bp(Bp::from_bp(1_500)),
            Milli::from_millis(1_500)
        );
    }

    #[test]
    fn milli_scale_bp_rounds_down() {
        // 333 * 5 000 = 1 665 000 ; / 10 000 = 166.5 -> 166
        assert_eq!(
            Milli::from_millis(333).scale_bp(Bp::from_bp(5_000)),
            Milli::from_millis(166)
        );
    }

    #[test]
    fn milli_scale_bp_rounds_negative_values_down() {
        // -333 * 5 000 = -1 665 000 ; / 10 000 = -166.5 -> -167 (towards minus infinity)
        assert_eq!(
            Milli::from_millis(-333).scale_bp(Bp::from_bp(5_000)),
            Milli::from_millis(-167)
        );
    }

    #[test]
    fn milli_scale_bp_saturates() {
        assert_eq!(
            Milli::from_millis(i64::MAX).scale_bp(Bp::from_bp(20_000)),
            Milli::from_millis(i64::MAX)
        );
        assert_eq!(
            Milli::from_millis(i64::MIN).scale_bp(Bp::from_bp(20_000)),
            Milli::from_millis(i64::MIN)
        );
    }

    #[test]
    fn ms_scale_bp_rounds_down() {
        // 1 001 * 3 333 = 3 336 333 ; / 10 000 = 333.6333 -> 333
        assert_eq!(
            Ms::from_millis(1_001).scale_bp(Bp::from_bp(3_333)),
            Ms::from_millis(333)
        );
    }

    #[test]
    fn ms_scale_bp_ceil_rounds_up() {
        // 1 001 * 3 333 = 3 336 333 ; / 10 000 = 333.6333 -> 334
        assert_eq!(
            Ms::from_millis(1_001).scale_bp_ceil(Bp::from_bp(3_333)),
            Ms::from_millis(334)
        );
    }

    #[test]
    fn ms_scale_bp_ceil_keeps_exact_values() {
        // 20 000 * 5 000 = 100 000 000 ; / 10 000 = 10 000 exactly
        assert_eq!(
            Ms::from_millis(20_000).scale_bp_ceil(Bp::from_bp(5_000)),
            Ms::from_millis(10_000)
        );
    }

    #[test]
    fn ms_scale_bp_saturates() {
        assert_eq!(
            Ms::from_millis(u64::MAX).scale_bp(Bp::from_bp(20_000)),
            Ms::from_millis(u64::MAX)
        );
        assert_eq!(
            Ms::from_millis(u64::MAX).scale_bp_ceil(Bp::from_bp(20_000)),
            Ms::from_millis(u64::MAX)
        );
    }

    #[test]
    fn bp_product_rounds_down() {
        // 5 000 * 3 333 = 16 665 000 ; / 10 000 = 1 666.5 -> 1 666
        assert_eq!(
            Bp::from_bp(5_000).mul_bp(Bp::from_bp(3_333)),
            Bp::from_bp(1_666)
        );
        assert_eq!(Bp::ONE.mul_bp(Bp::from_bp(1_234)), Bp::from_bp(1_234));
    }

    #[test]
    fn bp_product_saturates() {
        assert_eq!(
            Bp::from_bp(u32::MAX).mul_bp(Bp::from_bp(u32::MAX)),
            Bp::from_bp(u32::MAX)
        );
    }

    #[test]
    fn bp_add_and_sub_saturate() {
        assert_eq!(Bp::from_bp(u32::MAX) + Bp::ONE, Bp::from_bp(u32::MAX));
        assert_eq!(Bp::from_bp(10) - Bp::from_bp(20), Bp::ZERO);
        assert_eq!(Bp::from_bp(1_500) + Bp::from_bp(500), Bp::from_bp(2_000));
    }

    #[test]
    fn milli_arithmetic_saturates() {
        assert_eq!(
            Milli::from_millis(i64::MAX) + Milli::from_millis(1),
            Milli::from_millis(i64::MAX)
        );
        assert_eq!(
            Milli::from_millis(i64::MIN) - Milli::from_millis(1),
            Milli::from_millis(i64::MIN)
        );
        assert_eq!(
            Milli::from_millis(i64::MAX) * 2,
            Milli::from_millis(i64::MAX)
        );
        assert_eq!(Milli::from_units(i64::MAX), Milli::from_millis(i64::MAX));
    }

    #[test]
    fn milli_arithmetic_on_normal_values() {
        let mut stock = Milli::from_units(2);
        stock += Milli::from_millis(500);
        stock -= Milli::from_millis(250);
        // 2 000 + 500 - 250 = 2 250 ; * 3 = 6 750
        assert_eq!(stock, Milli::from_millis(2_250));
        assert_eq!(stock * 3, Milli::from_millis(6_750));
        assert_eq!(stock.as_millis(), 2_250);
    }

    #[test]
    fn milli_checked_arithmetic_reports_overflow() {
        assert_eq!(
            Milli::from_millis(i64::MAX).checked_add(Milli::from_millis(1)),
            None
        );
        assert_eq!(
            Milli::from_millis(i64::MIN).checked_sub(Milli::from_millis(1)),
            None
        );
        assert_eq!(
            Milli::from_millis(1).checked_add(Milli::from_millis(2)),
            Some(Milli::from_millis(3))
        );
        assert_eq!(
            Milli::from_millis(1).checked_sub(Milli::from_millis(2)),
            Some(Milli::from_millis(-1))
        );
    }

    #[test]
    fn milli_whole_units_rounds_down() {
        assert_eq!(Milli::from_millis(2_999).whole_units(), 2);
        assert_eq!(Milli::from_millis(-1).whole_units(), -1);
        assert_eq!(Milli::ZERO.whole_units(), 0);
    }

    #[test]
    fn ms_arithmetic_saturates() {
        assert_eq!(Ms::from_millis(5) - Ms::from_millis(10), Ms::ZERO);
        assert_eq!(
            Ms::from_millis(u64::MAX) + Ms::from_millis(1),
            Ms::from_millis(u64::MAX)
        );
        assert_eq!(Ms::from_millis(u64::MAX) * 2, Ms::from_millis(u64::MAX));
        assert_eq!(Ms::from_seconds(u64::MAX), Ms::from_millis(u64::MAX));
    }

    #[test]
    fn ms_arithmetic_on_normal_values() {
        let mut elapsed = Ms::from_seconds(2);
        elapsed += Ms::from_millis(250);
        elapsed -= Ms::from_millis(50);
        // 2 000 + 250 - 50 = 2 200 ; * 2 = 4 400
        assert_eq!(elapsed, Ms::from_millis(2_200));
        assert_eq!(elapsed * 2, Ms::from_millis(4_400));
        assert_eq!(elapsed.as_millis(), 2_200);
    }

    #[test]
    fn ms_checked_arithmetic_reports_overflow() {
        assert_eq!(Ms::from_millis(1).checked_sub(Ms::from_millis(2)), None);
        assert_eq!(
            Ms::from_millis(u64::MAX).checked_add(Ms::from_millis(1)),
            None
        );
        assert_eq!(
            Ms::from_millis(3).checked_sub(Ms::from_millis(2)),
            Some(Ms::from_millis(1))
        );
        assert_eq!(
            Ms::from_millis(3).checked_add(Ms::from_millis(2)),
            Some(Ms::from_millis(5))
        );
    }

    #[test]
    fn units_are_ordered() {
        assert!(Milli::from_millis(-1) < Milli::ZERO);
        assert!(Ms::from_millis(1) > Ms::ZERO);
        assert!(Bp::ONE > Bp::ZERO);
    }

    #[test]
    fn units_serialize_as_plain_integers() {
        assert_eq!(
            serde_json::to_string(&Milli::from_millis(-2_500)).unwrap(),
            "-2500"
        );
        assert_eq!(serde_json::to_string(&Ms::from_millis(100)).unwrap(), "100");
        assert_eq!(serde_json::to_string(&Bp::from_bp(1_500)).unwrap(), "1500");
        assert_eq!(
            serde_json::from_str::<Milli>("-2500").unwrap(),
            Milli::from_millis(-2_500)
        );
        assert_eq!(
            serde_json::from_str::<Ms>("100").unwrap(),
            Ms::from_millis(100)
        );
        assert_eq!(
            serde_json::from_str::<Bp>("1500").unwrap(),
            Bp::from_bp(1_500)
        );
    }

    #[test]
    fn fraction_text_is_read_in_basis_points() {
        assert_eq!(Bp::parse_fraction("0.15"), Ok(Bp::from_bp(1_500)));
        assert_eq!(Bp::parse_fraction("1"), Ok(Bp::ONE));
        assert_eq!(Bp::parse_fraction("0.0001"), Ok(Bp::from_bp(1)));
        assert_eq!(Bp::parse_fraction("1.25"), Ok(Bp::from_bp(12_500)));
    }

    #[test]
    fn fraction_with_five_decimals_is_refused() {
        assert_eq!(
            Bp::parse_fraction("0.12345"),
            Err(DecimalError::TooManyDecimals {
                text: "0.12345".to_owned(),
                max: 4
            })
        );
    }

    #[test]
    fn negative_fraction_is_refused() {
        assert_eq!(
            Bp::parse_fraction("-0.1"),
            Err(DecimalError::Negative {
                text: "-0.1".to_owned()
            })
        );
    }

    #[test]
    fn fraction_out_of_range_is_refused() {
        // 429 497 * 10 000 = 4 294 970 000 > u32::MAX = 4 294 967 295
        assert_eq!(
            Bp::parse_fraction("429497"),
            Err(DecimalError::OutOfRange {
                text: "429497".to_owned()
            })
        );
    }

    #[test]
    fn quantity_text_is_read_in_milli_units() {
        assert_eq!(Milli::parse_units("2.5"), Ok(Milli::from_millis(2_500)));
        assert_eq!(Milli::parse_units("3"), Ok(Milli::from_millis(3_000)));
        assert_eq!(Milli::parse_units("0.001"), Ok(Milli::from_millis(1)));
        assert_eq!(Milli::parse_units("-2.5"), Ok(Milli::from_millis(-2_500)));
    }

    #[test]
    fn quantity_with_four_decimals_is_refused() {
        assert_eq!(
            Milli::parse_units("0.0005"),
            Err(DecimalError::TooManyDecimals {
                text: "0.0005".to_owned(),
                max: 3
            })
        );
    }

    #[test]
    fn quantity_out_of_range_is_refused() {
        let text = "99999999999999999999";
        assert_eq!(
            Milli::parse_units(text),
            Err(DecimalError::OutOfRange {
                text: text.to_owned()
            })
        );
    }

    #[test]
    fn duration_text_is_read_in_milliseconds() {
        assert_eq!(Ms::parse_seconds("1.5"), Ok(Ms::from_millis(1_500)));
        assert_eq!(Ms::parse_seconds("30"), Ok(Ms::from_millis(30_000)));
    }

    #[test]
    fn negative_duration_is_refused() {
        assert_eq!(
            Ms::parse_seconds("-1"),
            Err(DecimalError::Negative {
                text: "-1".to_owned()
            })
        );
    }

    #[test]
    fn malformed_decimal_text_is_refused() {
        for text in [
            "", "-", ".5", "5.", "+1", " 1", "1 ", "1e3", "1E3", "1.2.3", "0x10", "1,5", "--1",
        ] {
            assert_eq!(
                Milli::parse_units(text),
                Err(DecimalError::InvalidSyntax {
                    text: text.to_owned()
                }),
                "{text:?}"
            );
        }
    }
}
