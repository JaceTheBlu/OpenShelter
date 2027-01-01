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
        let leap = self.year.is_multiple_of(4) && !self.year.is_multiple_of(100)
            || self.year.is_multiple_of(400);
        let days = match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        };
        self.year >= FIRST_YEAR && self.year <= LAST_YEAR && self.day >= 1 && self.day <= days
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
