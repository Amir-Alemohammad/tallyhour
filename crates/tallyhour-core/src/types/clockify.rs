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
