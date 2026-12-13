use chrono::NaiveDateTime;
use tallyhour_lib::types::EntryView;

use super::{d, tray_fixture::TrayFixture, utc};

/// Fixed times and entries for the reminder tests (Monday is December 14, 2026).
pub struct ReminderFixture;

impl ReminderFixture {
    /// A local wall-clock time on the given day of December 2026, seconds zero.
    pub fn at(day: u32, h: u32, m: u32) -> NaiveDateTime {
        d(2026, 12, day).and_hms_opt(h, m, 0).unwrap()
    }

    /// When the watched entries started: Monday December 14, 2026 at 08:00 UTC.
    pub fn t0() -> i64 {
        utc(2026, 12, 14, 8, 0)
    }

    /// A running "Platform API" entry with the given id, started at `t0()`.
    pub fn running(id: i64) -> EntryView {
        TrayFixture::running_view(id, "x", "Platform API", Self::t0())
    }

    /// `t0()` plus `minutes`.
    pub fn after(minutes: i64) -> i64 {
        Self::t0() + minutes * tallyhour_core::constants::MILLIS_PER_MINUTE
    }
}
