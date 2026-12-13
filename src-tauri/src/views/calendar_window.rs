use chrono::{NaiveDate, NaiveDateTime, Timelike};
use tallyhour_core::constants::{MINUTES_PER_DAY, MINUTES_PER_HOUR};

use crate::constants::{CALENDAR_END_HOUR, CALENDAR_FIRST_HOUR, CALENDAR_MIN_BLOCK_MINUTES};
use crate::types::{BlockSpan, HourSlotView, LiveGrowth};

/// The visible hours of a calendar day and where an entry sits in them.
pub struct CalendarWindow;

impl CalendarWindow {
    /// Length of the window in minutes (07:00-20:00).
    pub fn minutes() -> i64 {
        (CALENDAR_END_HOUR - CALENDAR_FIRST_HOUR) * MINUTES_PER_HOUR
    }

    /// One slot per window hour: `07:00`-`08:00` ... `19:00`-`20:00`.
    pub fn hours() -> Vec<HourSlotView> {
        (CALENDAR_FIRST_HOUR..CALENDAR_END_HOUR)
            .map(|hour| HourSlotView {
                from: Self::hour_text(hour),
                to: Self::hour_text(hour + 1),
            })
            .collect()
    }

    /// Clips an entry that starts on `day` to the window; no entry is ever hidden.
    pub fn span(day: NaiveDate, start: NaiveDateTime, end: NaiveDateTime) -> BlockSpan {
        let start_minute = Self::minute_of_day(start);
        let end_minute = Self::end_minute(day, start_minute, end);
        let first = CALENDAR_FIRST_HOUR * MINUTES_PER_HOUR;
        let last = CALENDAR_END_HOUR * MINUTES_PER_HOUR;
        let top = start_minute.clamp(first, last) - first;
        let visible = end_minute.min(last) - first - top;
        BlockSpan {
            top: top.min(Self::minutes() - CALENDAR_MIN_BLOCK_MINUTES),
            height: visible.max(CALENDAR_MIN_BLOCK_MINUTES),
            visible,
            cut_top: start_minute < first,
            cut_bottom: end_minute > last,
        }
    }

    /// How much a running block shows now (negative while it is still above the window) and how far it may grow.
    pub fn growth(span: &BlockSpan) -> LiveGrowth {
        LiveGrowth {
            visible_minutes: span.visible,
            limit_minutes: Self::minutes() - span.top,
        }
    }

    fn hour_text(hour: i64) -> String {
        format!("{hour:02}:00")
    }

    fn minute_of_day(at: NaiveDateTime) -> i64 {
        i64::from(at.hour()) * MINUTES_PER_HOUR + i64::from(at.minute())
    }

    /// The end minute on the start day: midnight when the end is on a later date, and
    /// the start when the wall clock went backwards (a fall-back change).
    fn end_minute(day: NaiveDate, start_minute: i64, end: NaiveDateTime) -> i64 {
        if end.date() > day {
            MINUTES_PER_DAY
        } else {
            Self::minute_of_day(end).max(start_minute)
        }
    }
}
