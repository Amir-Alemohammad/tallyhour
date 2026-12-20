use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::constants::{MINUTES_PER_HOUR, WHOLE_PERCENT};
use crate::duration::DurationFormat;

/// The one place report numbers become text.
pub struct NumberText;

impl NumberText {
    /// Minutes rounded half away from zero.
    pub fn whole_minutes(minutes: Decimal) -> i64 {
        Self::round(minutes, 0).to_i64().unwrap_or(0)
    }

    /// `H:MM` of fractional minutes, rounded half away from zero.
    pub fn hm_rounded(minutes: Decimal) -> String {
        DurationFormat::hm(Self::whole_minutes(minutes))
    }

    /// `Hh MMm` of fractional minutes, rounded half away from zero.
    pub fn hours_minutes_rounded(minutes: Decimal) -> String {
        DurationFormat::hours_minutes(Self::whole_minutes(minutes))
    }

    /// `part` as a share of `whole` with one decimal and no `%`; `0.0` when `whole` is 0.
    pub fn percent(part: Decimal, whole: Decimal) -> String {
        if whole.is_zero() {
            return format!("{:.1}", Decimal::ZERO);
        }
        let share = Self::round(part * Decimal::from(WHOLE_PERCENT) / whole, 1);
        format!("{share:.1}")
    }

    /// Minutes as hours with two decimals, half away from zero: `4930` is `82.17`.
    pub fn decimal_hours(minutes: i64) -> String {
        let hours = Decimal::from(minutes) / Decimal::from(MINUTES_PER_HOUR);
        format!("{:.2}", Self::round(hours, 2))
    }

    fn round(value: Decimal, places: u32) -> Decimal {
        value.round_dp_with_strategy(places, RoundingStrategy::MidpointAwayFromZero)
    }
}
