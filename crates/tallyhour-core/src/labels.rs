use chrono::{Datelike, NaiveDate};

use crate::constants::{LABEL_RANGE_SEPARATOR, MONTH_ABBREVIATIONS, WEEKDAY_ABBREVIATIONS};

/// Date labels shared by period titles, groups, the weekly matrix and the chart.
pub struct DateLabels;

impl DateLabels {
    /// `Nov 3`.
    pub fn day(date: NaiveDate) -> String {
        format!("{} {}", Self::month(date), date.day())
    }

    /// `Nov 1` for one day, `Nov 2–8` within a month, `Nov 30–Dec 6` across months.
    pub fn range(start: NaiveDate, end: NaiveDate) -> String {
        if start == end {
            return Self::day(start);
        }
        let end_label = if start.month() == end.month() && start.year() == end.year() {
            end.day().to_string()
        } else {
            Self::day(end)
        };
        format!("{}{LABEL_RANGE_SEPARATOR}{end_label}", Self::day(start))
    }

    /// `Tue, Nov 3`.
    pub fn weekday_day(date: NaiveDate) -> String {
        let weekday = Self::weekday(date);
        format!("{weekday}, {}", Self::day(date))
    }

    /// `Mon 7`.
    pub fn weekday_number(date: NaiveDate) -> String {
        let weekday = Self::weekday(date);
        format!("{weekday} {}", date.day())
    }

    /// `Nov 3, 2026`.
    pub fn full_date(date: NaiveDate) -> String {
        format!("{}, {}", Self::day(date), date.year())
    }

    /// `Nov 2026`.
    pub fn month_year(date: NaiveDate) -> String {
        format!("{} {}", Self::month(date), date.year())
    }

    fn weekday(date: NaiveDate) -> &'static str {
        WEEKDAY_ABBREVIATIONS[date.weekday().num_days_from_monday() as usize]
    }

    fn month(date: NaiveDate) -> &'static str {
        MONTH_ABBREVIATIONS[date.month0() as usize]
    }
}
