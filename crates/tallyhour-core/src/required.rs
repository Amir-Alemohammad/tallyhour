use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::MINUTES_PER_HOUR;
use crate::types::{Period, Ratio, YearMonth};

/// Required working time: a default monthly hour count with per-month overrides.
#[derive(Debug, Clone, PartialEq)]
pub struct RequiredHours {
    default_hours: u32,
    overrides: BTreeMap<YearMonth, u32>,
}

impl RequiredHours {
    /// Hours are a `u32` and weekday counts at most 31, so these ratios stay far inside i128.
    const BOUNDED: &'static str = "required-minutes arithmetic is bounded";

    pub fn new(default_hours: u32, overrides: BTreeMap<YearMonth, u32>) -> Self {
        Self {
            default_hours,
            overrides,
        }
    }

    pub fn default_hours(&self) -> u32 {
        self.default_hours
    }

    pub fn month_hours(&self, ym: YearMonth) -> u32 {
        self.overrides
            .get(&ym)
            .copied()
            .unwrap_or(self.default_hours)
    }

    pub fn month_minutes(&self, ym: YearMonth) -> Decimal {
        Decimal::from(i64::from(self.month_hours(ym)) * MINUTES_PER_HOUR)
    }

    /// Exact required minutes: each month's share by weekdays inside the period.
    pub fn period_minutes_ratio(&self, period: &Period) -> Ratio {
        period
            .months()
            .into_iter()
            .fold(Ratio::from_int(0), |total, ym| {
                total
                    .checked_add(self.month_share(period, ym))
                    .expect(Self::BOUNDED)
            })
    }

    /// Display-only decimal view of `period_minutes_ratio`.
    pub fn period_minutes(&self, period: &Period) -> Decimal {
        self.period_minutes_ratio(period).to_decimal()
    }

    pub fn day_target_minutes(&self, date: NaiveDate) -> Decimal {
        if !WorkCalendar::is_weekday(date) {
            return Decimal::ZERO;
        }
        self.share(YearMonth::of(date), 1).to_decimal()
    }

    fn month_share(&self, period: &Period, ym: YearMonth) -> Ratio {
        self.share(ym, WorkCalendar::weekdays_in(period, ym))
    }

    fn share(&self, ym: YearMonth, weekdays: u32) -> Ratio {
        let month_weekdays = WorkCalendar::weekdays_in_month(ym);
        if month_weekdays == 0 {
            return Ratio::from_int(0);
        }
        Ratio::from_decimal(self.month_minutes(ym))
            .checked_mul(Ratio::from_int(i64::from(weekdays)))
            .and_then(|scaled| scaled.checked_div(Ratio::from_int(i64::from(month_weekdays))))
            .expect(Self::BOUNDED)
    }
}
