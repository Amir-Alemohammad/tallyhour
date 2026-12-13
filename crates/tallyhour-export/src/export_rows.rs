use tallyhour_core::types::report::{Report, ReportRow};

/// The report rows in the order every export lists them. Core rows are newest first.
pub struct ExportRows;

impl ExportRows {
    /// Oldest first, by `(date, start, entry_id)`.
    pub fn oldest_first(report: &Report) -> Vec<&ReportRow> {
        let mut rows: Vec<&ReportRow> = report.rows.iter().collect();
        rows.sort_by_key(|row| (row.date, row.start, row.entry_id));
        rows
    }
}
