use chrono::{DateTime, FixedOffset, Local, LocalResult, NaiveDateTime, TimeZone};

use crate::constants::MAX_ZONE_OFFSET_MINUTES;
use crate::utc_instant::UtcInstant;

/// Converts UTC epoch milliseconds into a local wall-clock time.
pub trait LocalZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime;

    /// The inverse of `local`. An ambiguous (fall-back) time maps to the earliest
    /// instant; a skipped (spring-forward) time gives `None`.
    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64>;

    /// Whether `local` names two instants (a fall-back hour). A zone without
    /// offset changes never repeats an hour.
    fn is_ambiguous(&self, _local: NaiveDateTime) -> bool {
        false
    }
}

/// The operating system's local time zone.
pub struct SystemZone;

impl LocalZone for SystemZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&Local)
            .naive_local()
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        Self::earliest_ms(Local.from_local_datetime(&local))
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        matches!(
            Local.from_local_datetime(&local),
            LocalResult::Ambiguous(..)
        )
    }
}

impl SystemZone {
    /// Picks the smaller instant itself: chrono's `earliest()` returns the later
    /// instant for ambiguous `Local` times on some platforms.
    fn earliest_ms(result: LocalResult<DateTime<Local>>) -> Option<i64> {
        match result {
            LocalResult::Single(at) => Some(at.timestamp_millis()),
            LocalResult::Ambiguous(a, b) => Some(a.timestamp_millis().min(b.timestamp_millis())),
            LocalResult::None => None,
        }
    }
}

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
