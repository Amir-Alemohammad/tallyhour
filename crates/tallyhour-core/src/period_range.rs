use chrono::{Days, NaiveDate, NaiveTime};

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
        let margin = Days::new(UTC_QUERY_MARGIN_DAYS);
        let after_end = Self::add_days(period.end, Days::new(1));
        (
            Self::utc_midnight_ms(Self::sub_days(period.start, margin)),
            Self::utc_midnight_ms(Self::add_days(after_end, margin)),
        )
    }

    fn add_days(date: NaiveDate, days: Days) -> NaiveDate {
        date.checked_add_days(days).unwrap_or(NaiveDate::MAX)
    }

    fn sub_days(date: NaiveDate, days: Days) -> NaiveDate {
        date.checked_sub_days(days).unwrap_or(NaiveDate::MIN)
    }

    fn utc_midnight_ms(date: NaiveDate) -> i64 {
        date.and_time(NaiveTime::MIN).and_utc().timestamp_millis()
    }
}
