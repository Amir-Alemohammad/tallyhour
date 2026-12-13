use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::types::{Period, YearMonth};

/// Weekday arithmetic. The week starts on Monday; weekdays are Monday to Friday.
pub struct WorkCalendar;

impl WorkCalendar {
    pub fn is_weekday(date: NaiveDate) -> bool {
        !matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
    }

    pub fn weekdays_in_month(ym: YearMonth) -> u32 {
        Self::count_weekdays(ym.first_day(), ym.last_day())
    }

    /// Weekdays of `ym` that fall inside `period`.
    pub fn weekdays_in(period: &Period, ym: YearMonth) -> u32 {
        let start = period.start.max(ym.first_day());
        let end = period.end.min(ym.last_day());
        Self::count_weekdays(start, end)
    }

    pub fn weekdays_in_period(period: &Period) -> u32 {
        Self::count_weekdays(period.start, period.end)
    }

    pub fn monday_of(date: NaiveDate) -> NaiveDate {
        date - Duration::days(date.weekday().num_days_from_monday() as i64)
    }

    fn count_weekdays(start: NaiveDate, end: NaiveDate) -> u32 {
        start
            .iter_days()
            .take_while(|day| *day <= end)
            .filter(|day| Self::is_weekday(*day))
            .count() as u32
    }
}
