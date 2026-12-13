use tallyhour_lib::types::{EntryView, IdlePeriod};

use super::{tray_fixture::TrayFixture, utc};

/// Fixed times and entries for the idle watch tests.
pub struct IdleFixture;

impl IdleFixture {
    /// The idle threshold, in minutes, used by the tests.
    pub const THRESHOLD: u32 = 10;
    pub const ENTRY_ID: i64 = 7;
    const HOUR_MS: i64 = 3_600_000;

    /// Wednesday December 9, 2026 at 10:00 UTC.
    pub fn t() -> i64 {
        utc(2026, 12, 9, 10, 0)
    }

    /// Entry 7, running since one hour before `t()`.
    pub fn entry() -> EntryView {
        Self::entry_started(Self::ENTRY_ID, Self::t() - Self::HOUR_MS)
    }

    /// A running entry with the given id and start.
    pub fn entry_started(id: i64, start_ms: i64) -> EntryView {
        TrayFixture::running_view(id, "x", "No project", start_ms)
    }

    /// The period the watch reports for entry 7.
    pub fn period(since_ms: i64, back_ms: i64) -> IdlePeriod {
        IdlePeriod {
            entry_id: Self::ENTRY_ID,
            since_ms,
            back_ms,
        }
    }
}
