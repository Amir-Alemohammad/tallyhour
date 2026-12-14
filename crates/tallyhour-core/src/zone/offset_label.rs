use crate::constants::{MILLIS_PER_MINUTE, MINUTES_PER_HOUR};
use crate::zone::LocalZone;

/// Formats a zone's offset from UTC, such as `UTC+03:30`.
pub struct OffsetLabel;

impl OffsetLabel {
    pub fn at(zone: &dyn LocalZone, utc_ms: i64) -> String {
        let local_ms = zone.local(utc_ms).and_utc().timestamp_millis();
        let minutes = (local_ms - utc_ms) / MILLIS_PER_MINUTE;
        let sign = if minutes < 0 { '-' } else { '+' };
        let abs = minutes.abs();
        format!(
            "UTC{sign}{:02}:{:02}",
            abs / MINUTES_PER_HOUR,
            abs % MINUTES_PER_HOUR
        )
    }
}
