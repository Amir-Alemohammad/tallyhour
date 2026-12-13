use chrono::NaiveDate;

/// The current instant and the local calendar date it falls on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Now {
    pub utc_ms: i64,
    pub today: NaiveDate,
}
