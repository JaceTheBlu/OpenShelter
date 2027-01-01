//! The date sent by the host (GAME_RULES § 12.8). The core has no clock.

use serde::{Deserialize, Serialize};

use crate::data::defs::MonthDay;

/// A local date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarDate {
    /// Year, 2000 to 2999.
    pub year: u16,
    /// Month, 1 to 12.
    pub month: u8,
    /// Day of the month, from 1.
    pub day: u8,
}

const FIRST_YEAR: u16 = 2_000;
const LAST_YEAR: u16 = 2_999;

impl CalendarDate {
    /// True for a day that exists, from 2000 to 2999.
    #[must_use]
    pub const fn is_valid(self) -> bool {
        let days = self.days_in(self.month);
        self.year >= FIRST_YEAR && self.year <= LAST_YEAR && self.day >= 1 && self.day <= days
    }

    /// Days since 2000-01-01 (which is 0), for a valid date.
    #[must_use]
    pub fn day_number(self) -> u32 {
        let year = u32::from(self.year.saturating_sub(FIRST_YEAR));
        // Leap years before this one since 2000, which is one.
        let leaps = |end: u32, every: u32| end.div_ceil(every);
        let leap_days = leaps(year, 4) - leaps(year, 100) + leaps(year, 400);
        let months: u32 = (1..self.month)
            .map(|month| u32::from(self.days_in(month)))
            .sum();
        year * 365 + leap_days + months + u32::from(self.day.saturating_sub(1))
    }

    /// Number of days of `month` in the year of this date; 0 for no month.
    const fn days_in(self, month: u8) -> u8 {
        let leap = self.year.is_multiple_of(4) && !self.year.is_multiple_of(100)
            || self.year.is_multiple_of(400);
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// The month and day.
    #[must_use]
    pub const fn month_day(self) -> MonthDay {
        MonthDay {
            month: self.month,
            day: self.day,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(year: u16, month: u8, day: u8) -> u32 {
        CalendarDate { year, month, day }.day_number()
    }

    #[test]
    fn days_are_counted_from_the_first_of_2000() {
        assert_eq!(number(2000, 1, 1), 0);
        // 2000 is a leap year: January 31, February 29.
        assert_eq!(number(2000, 3, 1), 60);
        assert_eq!(number(2001, 1, 1), 366);
        // 2000 to 2026: 27 years of 365 days and 7 leap days.
        assert_eq!(number(2027, 1, 1), 27 * 365 + 7);
        assert_eq!(number(2101, 1, 1) - number(2100, 1, 1), 365);
    }
}
