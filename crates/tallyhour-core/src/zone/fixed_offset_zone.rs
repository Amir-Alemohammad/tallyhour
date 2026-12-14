use chrono::{FixedOffset, NaiveDateTime, TimeZone};

use crate::constants::MAX_ZONE_OFFSET_MINUTES;
use crate::utc_instant::UtcInstant;
use crate::zone::LocalZone;

/// A constant offset from UTC, useful for tests and fixed-zone settings.
pub struct FixedOffsetZone {
    offset: FixedOffset,
}

impl FixedOffsetZone {
    /// Offsets beyond +-24h are clamped to +-23:59 rather than rejected.
    pub fn new(offset_minutes: i32) -> FixedOffsetZone {
        let minutes = offset_minutes.clamp(-MAX_ZONE_OFFSET_MINUTES, MAX_ZONE_OFFSET_MINUTES);
        let offset = FixedOffset::east_opt(minutes * 60).expect("clamped offset is in range");
        FixedOffsetZone { offset }
    }

    /// The UTC zone itself.
    pub fn utc() -> FixedOffsetZone {
        Self::new(0)
    }
}

impl LocalZone for FixedOffsetZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&self.offset)
            .naive_local()
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        self.offset
            .from_local_datetime(&local)
            .single()
            .map(|at| at.timestamp_millis())
    }
}
