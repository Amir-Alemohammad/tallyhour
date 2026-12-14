use crate::constants::{COLUMN_END, COLUMN_START};
use crate::types::{ExportDocument, ReportKind, Table};

/// The header row of the CSV. The Detailed report's time columns also name the work zone, as
/// that file has no header block to state it in.
pub struct CsvHeaders;

impl CsvHeaders {
    pub fn of(doc: &ExportDocument, table: &Table) -> Vec<String> {
        table
            .columns
            .iter()
            .map(|column| Self::header(doc, &column.header))
            .collect()
    }

    fn header(doc: &ExportDocument, header: &str) -> String {
        let is_time = header == COLUMN_START || header == COLUMN_END;
        if doc.kind == ReportKind::Detailed && is_time {
            return format!("{header} ({})", doc.zone_name);
        }
        header.to_string()
    }
}
