use chrono::{DateTime, LocalResult, TimeZone};

/// Resolves a local-time lookup into UTC milliseconds under the `LocalZone` contract.
pub struct EarliestInstant;

impl EarliestInstant {
    /// Picks the smaller instant itself: chrono's `earliest()` returns the later
    /// instant for ambiguous `Local` times on some platforms.
    pub fn ms<Tz: TimeZone>(result: LocalResult<DateTime<Tz>>) -> Option<i64> {
        match result {
            LocalResult::Single(at) => Some(at.timestamp_millis()),
            LocalResult::Ambiguous(a, b) => Some(a.timestamp_millis().min(b.timestamp_millis())),
            LocalResult::None => None,
        }
    }

    /// Whether the lookup found two instants (a fall-back hour).
    pub fn is_ambiguous<Tz: TimeZone>(result: &LocalResult<DateTime<Tz>>) -> bool {
        matches!(result, LocalResult::Ambiguous(..))
    }
}
