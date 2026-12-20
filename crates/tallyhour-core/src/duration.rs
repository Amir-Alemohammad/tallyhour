use crate::constants::{
    MILLIS_PER_MINUTE, MILLIS_PER_MINUTE_HALF, MILLIS_PER_SECOND, MINUTES_PER_HOUR,
    SECONDS_PER_MINUTE,
};
pub use crate::types::duration::DurationParts;

pub struct DurationFormat;

impl DurationFormat {
    /// Formats whole minutes as `H:MM`. Negative values clamp to zero.
    pub fn hm(minutes: i64) -> String {
        let parts = Self::parts(minutes);
        format!("{}:{:02}", parts.hours, parts.minutes)
    }

    /// Formats whole minutes as `Hh MMm` (`34h 00m`), which cannot be read as a clock time.
    /// Negative values clamp to zero.
    pub fn hours_minutes(minutes: i64) -> String {
        let parts = Self::parts(minutes);
        format!("{}h {:02}m", parts.hours, parts.minutes)
    }

    /// Splits whole minutes into hours and remaining minutes. Negative values clamp to zero.
    pub fn parts(minutes: i64) -> DurationParts {
        let total = minutes.max(0);
        DurationParts {
            hours: total / MINUTES_PER_HOUR,
            minutes: total % MINUTES_PER_HOUR,
        }
    }

    /// Formats milliseconds as a running clock `H:MM:SS`, seconds floored.
    /// Negative values clamp to zero.
    pub fn hms(ms: i64) -> String {
        Self::hms_from_seconds(ms.max(0) / MILLIS_PER_SECOND)
    }

    /// Formats whole seconds as a clock `H:MM:SS`. Negative values clamp to zero.
    pub fn hms_from_seconds(seconds: i64) -> String {
        let total_seconds = seconds.max(0);
        let parts = Self::parts(total_seconds / SECONDS_PER_MINUTE);
        format!(
            "{}:{:02}:{:02}",
            parts.hours,
            parts.minutes,
            total_seconds % SECONDS_PER_MINUTE
        )
    }

    /// Whole minutes in a span of milliseconds, half up. This is arithmetic, not
    /// formatting; it lives here so `TimeEntry::minutes` and the tray share one rule.
    pub fn minutes_of(ms: i64) -> i64 {
        (ms + MILLIS_PER_MINUTE_HALF).div_euclid(MILLIS_PER_MINUTE)
    }
}
