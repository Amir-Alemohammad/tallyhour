use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::MINUTES_PER_HOUR;
use crate::types::{Period, YearMonth};

/// Required working time: a default monthly hour count with per-month overrides.
#[derive(Debug, Clone, PartialEq)]
pub struct RequiredHours {
    default_hours: u32,
    overrides: BTreeMap<YearMonth, u32>,
}

impl RequiredHours {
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

    /// Exact (unrounded) required minutes: each month's share by weekdays inside the period.
    pub fn period_minutes(&self, period: &Period) -> Decimal {
        period
            .months()
            .into_iter()
            .map(|ym| self.month_share(period, ym))
            .sum()
    }

    pub fn day_target_minutes(&self, date: NaiveDate) -> Decimal {
        if !WorkCalendar::is_weekday(date) {
            return Decimal::ZERO;
        }
        let ym = YearMonth::of(date);
        self.share(ym, 1)
    }

    fn month_share(&self, period: &Period, ym: YearMonth) -> Decimal {
        self.share(ym, WorkCalendar::weekdays_in(period, ym))
    }

    fn share(&self, ym: YearMonth, weekdays: u32) -> Decimal {
        let month_weekdays = WorkCalendar::weekdays_in_month(ym);
        if month_weekdays == 0 {
            return Decimal::ZERO;
        }
        self.month_minutes(ym) * Decimal::from(weekdays) / Decimal::from(month_weekdays)
    }
}
