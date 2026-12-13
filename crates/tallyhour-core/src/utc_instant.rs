use chrono::{DateTime, Utc};

/// Builds UTC instants from epoch milliseconds.
pub struct UtcInstant;

impl UtcInstant {
    /// Converts epoch milliseconds to a UTC datetime. Timestamps outside
    /// chrono's representable range fall back to the Unix epoch.
    pub fn from_ms(utc_ms: i64) -> DateTime<Utc> {
        DateTime::from_timestamp_millis(utc_ms).unwrap_or(DateTime::UNIX_EPOCH)
    }
}
