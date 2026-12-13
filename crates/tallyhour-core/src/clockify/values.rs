use std::collections::HashSet;

use chrono::{NaiveDate, NaiveTime};

use crate::constants::{
    CLOCKIFY_BILLABLE_NO, CLOCKIFY_BILLABLE_YES, CLOCKIFY_DATE_SEPARATORS, CLOCKIFY_TAG_SEPARATOR,
    CLOCKIFY_YEAR_DIGITS, CLOCK_STYLE_LABEL_H12, CLOCK_STYLE_LABEL_H24, DATE_ORDER_LABEL_DAY_FIRST,
    DATE_ORDER_LABEL_MONTH_FIRST, DATE_ORDER_LABEL_YEAR_FIRST, HOURS_PER_HALF_DAY,
};
use crate::name_key::NameKey;
use crate::types::clockify::{ClockStyle, DateOrder};

impl DateOrder {
    pub fn label(&self) -> &'static str {
        match self {
            Self::DayFirst => DATE_ORDER_LABEL_DAY_FIRST,
            Self::MonthFirst => DATE_ORDER_LABEL_MONTH_FIRST,
            Self::YearFirst => DATE_ORDER_LABEL_YEAR_FIRST,
        }
    }
}

impl ClockStyle {
    pub fn label(&self) -> &'static str {
        match self {
            Self::H24 => CLOCK_STYLE_LABEL_H24,
            Self::H12 => CLOCK_STYLE_LABEL_H12,
        }
    }
}

/// Reads the text values of a Clockify row.
pub struct ClockifyValues;

impl ClockifyValues {
    pub fn date(text: &str, order: DateOrder) -> Option<NaiveDate> {
        let [first, second, third] = Self::date_parts(text.trim())?;
        let (year, month, day) = match order {
            DateOrder::YearFirst => (first, second, third),
            DateOrder::DayFirst => (third, second, first),
            DateOrder::MonthFirst => (third, first, second),
        };
        if year.len() != CLOCKIFY_YEAR_DIGITS || month.len() > 2 || day.len() > 2 {
            return None;
        }
        NaiveDate::from_ymd_opt(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
    }

    pub fn time(text: &str) -> Option<(NaiveTime, ClockStyle)> {
        let text = text.trim();
        let (clock, meridiem) = Self::split_meridiem(text);
        let mut parts = clock.trim_end().split(':');
        let hour = Self::digits(parts.next()?, 1, 2)?;
        let minute = Self::digits(parts.next()?, 2, 2)?;
        let second = parts.next().map_or(Some(0), |s| Self::digits(s, 2, 2))?;
        if parts.next().is_some() {
            return None;
        }
        match meridiem {
            None => Some((
                NaiveTime::from_hms_opt(hour, minute, second)?,
                ClockStyle::H24,
            )),
            Some(is_pm) => {
                if !(1..=HOURS_PER_HALF_DAY).contains(&hour) {
                    return None;
                }
                let base = hour % HOURS_PER_HALF_DAY;
                let hour = if is_pm {
                    base + HOURS_PER_HALF_DAY
                } else {
                    base
                };
                Some((
                    NaiveTime::from_hms_opt(hour, minute, second)?,
                    ClockStyle::H12,
                ))
            }
        }
    }

    pub fn billable(text: &str) -> Option<bool> {
        let text = text.trim().to_lowercase();
        if text.is_empty() || CLOCKIFY_BILLABLE_NO.contains(&text.as_str()) {
            Some(false)
        } else if CLOCKIFY_BILLABLE_YES.contains(&text.as_str()) {
            Some(true)
        } else {
            None
        }
    }

    pub fn tags(text: &str) -> Vec<String> {
        let mut seen = HashSet::<NameKey>::new();
        text.split(CLOCKIFY_TAG_SEPARATOR)
            .map(str::trim)
            .filter(|tag| !tag.is_empty() && seen.insert(NameKey::of(tag)))
            .map(str::to_string)
            .collect()
    }

    /// The three numeric parts of a date, split by one separator used twice.
    fn date_parts(text: &str) -> Option<[&str; 3]> {
        let separator = CLOCKIFY_DATE_SEPARATORS
            .into_iter()
            .find(|separator| text.contains(*separator))?;
        let parts: [&str; 3] = text.split(separator).collect::<Vec<_>>().try_into().ok()?;
        parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            .then_some(parts)
    }

    /// The clock text without a trailing AM/PM, and whether that was PM (`None` without one).
    fn split_meridiem(text: &str) -> (&str, Option<bool>) {
        let split_at = text.len().saturating_sub(2);
        match text.get(split_at..).map(str::to_ascii_lowercase).as_deref() {
            Some("am") => (&text[..split_at], Some(false)),
            Some("pm") => (&text[..split_at], Some(true)),
            _ => (text, None),
        }
    }

    fn digits(text: &str, min: usize, max: usize) -> Option<u32> {
        let valid = (min..=max).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
        valid.then(|| text.parse().ok()).flatten()
    }
}
