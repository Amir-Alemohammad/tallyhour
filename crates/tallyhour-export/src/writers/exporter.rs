use crate::document::DocumentBuilder;
use crate::pdf::PdfWriter;
use crate::types::{ExportError, ExportFormat, StatementInput};
use crate::writers::{CsvWriter, JsonWriter, XlsxWriter};

/// The file bytes of any export format.
pub struct Exporter;

impl Exporter {
    /// CSV, XLSX and PDF are written from the document, built once; JSON from the input itself.
    pub fn write(format: ExportFormat, input: &StatementInput) -> Result<Vec<u8>, ExportError> {
        match format {
            ExportFormat::Csv => CsvWriter::write(&DocumentBuilder::build(input)),
            ExportFormat::Xlsx => XlsxWriter::write(&DocumentBuilder::build(input)),
            ExportFormat::Pdf => PdfWriter::write(&DocumentBuilder::build(input)),
            ExportFormat::Json => JsonWriter::write(input),
        }
    }
}
