use chrono::{FixedOffset, Local, NaiveDateTime};

use crate::utc_instant::UtcInstant;

/// Converts UTC epoch milliseconds into a local wall-clock time.
pub trait LocalZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime;
}

/// The operating system's local time zone.
pub struct SystemZone;

impl LocalZone for SystemZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&Local)
            .naive_local()
    }
}

/// A constant offset from UTC, useful for tests and fixed-zone settings.
pub struct FixedOffsetZone {
    offset: FixedOffset,
}

impl FixedOffsetZone {
    const MAX_OFFSET_MINUTES: i32 = 24 * 60 - 1;

    /// Offsets beyond +-24h are clamped to +-23:59 rather than rejected.
    pub fn new(offset_minutes: i32) -> FixedOffsetZone {
        let minutes = offset_minutes.clamp(-Self::MAX_OFFSET_MINUTES, Self::MAX_OFFSET_MINUTES);
        let offset = FixedOffset::east_opt(minutes * 60).expect("clamped offset is in range");
        FixedOffsetZone { offset }
    }
}

impl LocalZone for FixedOffsetZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&self.offset)
            .naive_local()
    }
}
