use chrono::{Duration, NaiveDate, NaiveTime};

use crate::constants::UTC_QUERY_MARGIN_DAYS;
use crate::types::Period;

/// Maps a local-date period onto the UTC range to fetch its entries with.
pub struct PeriodRange;

impl PeriodRange {
    /// Half-open UTC epoch-millisecond range `[from, to)` that holds every entry
    /// starting on a local date inside `period`, in any zone up to +-24h: it runs from
    /// 00:00 UTC one day before the start to 00:00 UTC two days after the end.
    /// The range is deliberately wide; `ReportRows` re-filters by local date.
    pub fn utc_bounds(period: &Period) -> (i64, i64) {
        let margin = Duration::days(UTC_QUERY_MARGIN_DAYS);
        let after_end = period.end + Duration::days(1);
        (
            Self::utc_midnight_ms(period.start - margin),
            Self::utc_midnight_ms(after_end + margin),
        )
    }

    fn utc_midnight_ms(date: NaiveDate) -> i64 {
        date.and_time(NaiveTime::MIN).and_utc().timestamp_millis()
    }
}
