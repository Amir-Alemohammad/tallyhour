use std::borrow::Cow;
use std::fmt::Display;

use csv::{Terminator, WriterBuilder};

use super::csv_headers::CsvHeaders;
use crate::cell_text::CellText;
use crate::constants::{
    CSV_BOM, CSV_FORMULA_GUARD, CSV_FORMULA_TRIGGERS, CSV_MISSING_SECTION, CSV_RECORD_TERMINATOR,
};
use crate::document::SummaryTable;
use crate::types::{
    Cell, ExportDocument, ExportError, ReportKind, Row, RowStyle, SectionKind, Table,
};

/// UTF-8 CSV of the report kind's primary table, without total rows.
pub struct CsvWriter;

impl CsvWriter {
    pub fn write(doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let table = Self::primary_table(doc)?;
        let mut writer = WriterBuilder::new()
            .terminator(Terminator::Any(CSV_RECORD_TERMINATOR))
            .from_writer(CSV_BOM.to_vec());
        writer
            .write_record(CsvHeaders::of(doc, &table))
            .map_err(Self::failure)?;
        for row in table.rows.iter().filter(|row| row.style != RowStyle::Total) {
            writer
                .write_record(Self::record(row))
                .map_err(Self::failure)?;
        }
        writer
            .into_inner()
            .map_err(|e| Self::failure(e.into_error()))
    }

    fn primary_table(doc: &ExportDocument) -> Result<Cow<'_, Table>, ExportError> {
        let section = match doc.kind {
            ReportKind::Salary => return Ok(Cow::Owned(SummaryTable::of(doc))),
            ReportKind::Summary => SectionKind::Groups,
            ReportKind::Detailed => SectionKind::Entries,
            ReportKind::Weekly => SectionKind::Weekly,
        };
        doc.section(section)
            .map(|section| Cow::Borrowed(&section.table))
            .ok_or_else(|| ExportError::Csv(CSV_MISSING_SECTION.to_string()))
    }

    fn record(row: &Row) -> Vec<String> {
        row.cells.iter().map(Self::field).collect()
    }

    /// Plain cell text; text cells that could run as a formula get the guard prefix.
    fn field(cell: &Cell) -> String {
        let text = CellText::plain(cell);
        match cell {
            Cell::Text(_) if text.starts_with(CSV_FORMULA_TRIGGERS) => {
                format!("{CSV_FORMULA_GUARD}{text}")
            }
            _ => text,
        }
    }

    fn failure(error: impl Display) -> ExportError {
        ExportError::Csv(error.to_string())
    }
}
