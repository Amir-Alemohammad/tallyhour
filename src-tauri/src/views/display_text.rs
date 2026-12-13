use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};
use tallyhour_core::duration::DurationFormat;

use crate::constants::{ENTRY_PLURAL, ENTRY_SINGULAR, WHOLE_PERCENT};

/// The one place report numbers become text.
pub struct DisplayText;

impl DisplayText {
    /// Minutes rounded half away from zero.
    pub fn whole_minutes(minutes: Decimal) -> i64 {
        Self::round(minutes, 0).to_i64().unwrap_or(0)
    }

    /// `H:MM` of fractional minutes, rounded half away from zero.
    pub fn hm_rounded(minutes: Decimal) -> String {
        DurationFormat::hm(Self::whole_minutes(minutes))
    }

    /// `part` as a share of `whole` with one decimal and no `%`; `0.0` when `whole` is 0.
    pub fn percent(part: Decimal, whole: Decimal) -> String {
        if whole.is_zero() {
            return format!("{:.1}", Decimal::ZERO);
        }
        let share = Self::round(part * Decimal::from(WHOLE_PERCENT) / whole, 1);
        format!("{share:.1}")
    }

    /// `1 entry`, `71 entries`.
    pub fn entries(count: usize) -> String {
        let noun = if count == 1 {
            ENTRY_SINGULAR
        } else {
            ENTRY_PLURAL
        };
        format!("{count} {noun}")
    }

    fn round(value: Decimal, places: u32) -> Decimal {
        value.round_dp_with_strategy(places, RoundingStrategy::MidpointAwayFromZero)
    }
}
