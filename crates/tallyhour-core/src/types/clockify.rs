use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClockifyColumn {
    Project,
    Description,
    Tags,
    Billable,
    StartDate,
    StartTime,
    EndDate,
    EndTime,
}

/// One data row of a Clockify Detailed report; every field is trimmed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockifyRecord {
    /// 1-based line where the record starts; the header is line 1.
    pub line: u64,
    pub project: String,
    pub description: String,
    pub tags: String,
    pub billable: String,
    pub start_date: String,
    pub start_time: String,
    pub end_date: String,
    pub end_time: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClockifyTable {
    pub records: Vec<ClockifyRecord>,
}

/// The order of the three parts of a date in a Clockify file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DateOrder {
    DayFirst,
    MonthFirst,
    YearFirst,
}

/// What the dates of a file say about their order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateDetection {
    Known(DateOrder),
    Ambiguous,
}

/// Whether a file writes times on a 24-hour or a 12-hour clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockStyle {
    H24,
    H12,
}

/// A Clockify row read into UTC, ready to plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRow {
    pub line: u64,
    /// `None` when the Project cell is empty.
    pub project: Option<String>,
    pub description: String,
    pub tags: Vec<String>,
    pub billable: bool,
    pub start_utc_ms: i64,
    pub end_utc_ms: i64,
    /// The local start date as written in the file.
    pub start_date: NaiveDate,
}

/// Why a row was not imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkipReason {
    BadDate,
    BadTime,
    NoEnd,
    EndNotAfterStart,
    SkippedLocalTime,
    /// The start or the end (or both) falls in a repeated (fall-back) hour,
    /// so the row's instants and length cannot be known.
    AmbiguousLocalTime,
    BadBillable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedRow {
    pub line: u64,
    pub reason: SkipReason,
}

/// Every record of a file, as a row or a skip.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowsRead {
    pub rows: Vec<ImportRow>,
    pub skipped: Vec<SkippedRow>,
    /// `H12` if any time in the file had AM/PM.
    pub clock: ClockStyle,
    /// Every non-blank record of the file.
    pub row_count: usize,
}
