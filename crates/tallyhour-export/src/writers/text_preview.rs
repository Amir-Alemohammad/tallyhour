use crate::cell_text::CellText;
use crate::constants::{
    CSV_BOM, PREVIEW_CELL_SEPARATOR, PREVIEW_CUT_LINE, PREVIEW_MAX_LINES, PREVIEW_SHEET_CLOSE,
    PREVIEW_SHEET_OPEN,
};
use crate::document::DocumentBuilder;
use crate::types::{ExportError, ExportFormat, StatementInput, Table};
use crate::writers::Exporter;

/// The text shown in the export dialog for formats that are text, or read like it.
pub struct TextPreview;

impl TextPreview {
    /// `None` for PDF, which is previewed as pages; otherwise at most 60 lines, then `…`.
    pub fn of(format: ExportFormat, input: &StatementInput) -> Result<Option<String>, ExportError> {
        let text = match format {
            ExportFormat::Pdf => return Ok(None),
            ExportFormat::Csv | ExportFormat::Json => Self::written(format, input)?,
            ExportFormat::Xlsx => Self::sheets(input),
        };
        Ok(Some(Self::capped(text)))
    }

    /// The CSV or JSON writer's own output as text. A leading byte order mark (the CSV
    /// writer's) is dropped; JSON has none, so it passes through unchanged.
    fn written(format: ExportFormat, input: &StatementInput) -> Result<String, ExportError> {
        let bytes = Exporter::write(format, input)?;
        let text = bytes.strip_prefix(&CSV_BOM).unwrap_or(&bytes);
        Ok(String::from_utf8_lossy(text).into_owned())
    }

    /// Each worksheet as `[{sheet}]` and its tab-separated rows, a blank line between sheets.
    fn sheets(input: &StatementInput) -> String {
        DocumentBuilder::build(input)
            .sheets()
            .iter()
            .map(|(name, table)| Self::sheet(name, table))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn sheet(name: &str, table: &Table) -> String {
        let header = table
            .columns
            .iter()
            .map(|column| column.header.as_str())
            .collect::<Vec<_>>()
            .join(PREVIEW_CELL_SEPARATOR);
        let rows = table.rows.iter().map(|row| {
            row.cells
                .iter()
                .map(|cell| CellText::printed(row, cell))
                .collect::<Vec<_>>()
                .join(PREVIEW_CELL_SEPARATOR)
        });
        std::iter::once(format!("{PREVIEW_SHEET_OPEN}{name}{PREVIEW_SHEET_CLOSE}"))
            .chain(std::iter::once(header))
            .chain(rows)
            .map(|line| line + "\n")
            .collect()
    }

    /// Cuts the text after `PREVIEW_MAX_LINES` physical lines (`str::lines`), so a cell
    /// holding a newline counts as more than one line.
    fn capped(text: String) -> String {
        if text.lines().count() <= PREVIEW_MAX_LINES {
            return text;
        }
        let mut lines: Vec<&str> = text.lines().take(PREVIEW_MAX_LINES).collect();
        lines.push(PREVIEW_CUT_LINE);
        lines.join("\n")
    }
}
