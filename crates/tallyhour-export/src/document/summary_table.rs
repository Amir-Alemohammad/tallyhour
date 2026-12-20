use crate::constants::SUMMARY_KINDS;
use crate::document::ItemTable;
use crate::types::{Cell, ExportDocument, Row, SectionKind, Table};

/// The `Item` / `Value` table of the CSV statement and the XLSX summary sheet:
/// info rows, then the hours, pay and settings rows.
pub struct SummaryTable;

impl SummaryTable {
    /// Flat rows, as the CSV statement lists them.
    pub fn of(document: &ExportDocument) -> Table {
        Self::build(document, false)
    }

    /// The same rows with a bold caption row before each group, as the XLSX summary shows them.
    pub fn with_captions(document: &ExportDocument) -> Table {
        Self::build(document, true)
    }

    fn build(document: &ExportDocument, captions: bool) -> Table {
        let mut rows = document.info.clone();
        for kind in SUMMARY_KINDS {
            rows.extend(Self::group(document, kind, captions));
        }
        ItemTable::of(rows)
    }

    fn group(document: &ExportDocument, kind: SectionKind, captions: bool) -> Vec<Row> {
        let Some(section) = document.section(kind) else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        if let (true, Some(title)) = (captions, &section.print_title) {
            rows.push(ItemTable::strong(title, Cell::Text(String::new())));
        }
        rows.extend(section.table.rows.iter().cloned());
        rows
    }
}
