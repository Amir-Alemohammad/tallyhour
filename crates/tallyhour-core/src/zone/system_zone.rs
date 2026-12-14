use chrono::{Local, NaiveDateTime, TimeZone};

use crate::utc_instant::UtcInstant;
use crate::zone::{EarliestInstant, LocalZone};

/// The operating system's local time zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemZone;

impl LocalZone for SystemZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&Local)
            .naive_local()
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        EarliestInstant::ms(Local.from_local_datetime(&local))
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        EarliestInstant::is_ambiguous(&Local.from_local_datetime(&local))
    }
}
