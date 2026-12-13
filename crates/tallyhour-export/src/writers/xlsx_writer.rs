use rust_xlsxwriter::{Workbook, Worksheet, XlsxError};

use crate::constants::{XLSX_COLUMN_WIDTH, XLSX_FIRST_COLUMN_WIDTH};
use crate::types::{ExportDocument, ExportError, RowStyle, Table};
use crate::writers::XlsxFormats;

/// One worksheet per `ExportDocument::sheets()` entry.
pub struct XlsxWriter;

impl XlsxWriter {
    pub fn write(document: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        Self::build(document).map_err(|error| ExportError::Xlsx(error.to_string()))
    }

    fn build(document: &ExportDocument) -> Result<Vec<u8>, XlsxError> {
        let mut workbook = Workbook::new();
        for (name, table) in document.sheets() {
            let sheet = workbook.add_worksheet();
            sheet.set_name(name)?;
            Self::fill(sheet, &table)?;
        }
        workbook.save_to_buffer()
    }

    fn fill(sheet: &mut Worksheet, table: &Table) -> Result<(), XlsxError> {
        for (col, column) in table.columns.iter().enumerate() {
            let col = col as u16;
            let width = if col == 0 {
                XLSX_FIRST_COLUMN_WIDTH
            } else {
                XLSX_COLUMN_WIDTH
            };
            sheet.set_column_width(col, width)?;
            sheet.write_string_with_format(0, col, &column.header, &XlsxFormats::header())?;
        }
        for (index, row) in table.rows.iter().enumerate() {
            let bold = row.style != RowStyle::Normal;
            for (col, cell) in row.cells.iter().enumerate() {
                XlsxFormats::write_cell(sheet, index as u32 + 1, col as u16, cell, bold)?;
            }
        }
        Ok(())
    }
}
