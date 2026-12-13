use std::time::{SystemTime, UNIX_EPOCH};

/// Source of wall-clock time for `created_at` / `updated_at` columns.
pub struct Clock;

impl Clock {
    /// Current Unix time in milliseconds.
    pub fn now_ms() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0)
    }
}
