use chrono::{DateTime, FixedOffset, Local, NaiveDateTime};

/// Converts UTC epoch milliseconds into a local wall-clock time.
pub trait LocalZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime;
}

fn utc_datetime(utc_ms: i64) -> DateTime<chrono::Utc> {
    DateTime::from_timestamp_millis(utc_ms).unwrap_or(DateTime::UNIX_EPOCH)
}

/// The operating system's local time zone.
pub struct SystemZone;

impl LocalZone for SystemZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        utc_datetime(utc_ms).with_timezone(&Local).naive_local()
    }
}

/// A constant offset from UTC, useful for tests and fixed-zone settings.
pub struct FixedOffsetZone {
    offset: FixedOffset,
}

impl FixedOffsetZone {
    pub fn new(offset_minutes: i32) -> FixedOffsetZone {
        let offset = FixedOffset::east_opt(offset_minutes * 60)
            .unwrap_or(FixedOffset::east_opt(0).expect("zero offset"));
        FixedOffsetZone { offset }
    }
}

impl LocalZone for FixedOffsetZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        utc_datetime(utc_ms)
            .with_timezone(&self.offset)
            .naive_local()
    }
}
