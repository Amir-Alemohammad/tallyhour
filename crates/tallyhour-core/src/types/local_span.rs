use chrono::{NaiveDate, NaiveTime};

/// A local calendar date with a start and end wall-clock time. An end earlier
/// than the start means the next day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalSpan {
    pub date: NaiveDate,
    pub from: NaiveTime,
    pub to: NaiveTime,
}
