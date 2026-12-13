use crate::document::ItemTable;
use crate::types::{ExportDocument, SectionKind, Table};

/// The `Item` / `Value` table of the CSV statement and the XLSX summary sheet:
/// info rows, then statement rows, then settings rows.
pub struct SummaryTable;

impl SummaryTable {
    pub fn of(document: &ExportDocument) -> Table {
        let mut rows = document.info.clone();
        for kind in [SectionKind::Statement, SectionKind::Settings] {
            if let Some(section) = document.section(kind) {
                rows.extend(section.table.rows.iter().cloned());
            }
        }
        ItemTable::of(rows)
    }
}
