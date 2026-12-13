use crate::pdf::{PageLayout, PdfFonts, PdfRenderer};
use crate::types::{ExportDocument, ExportError};

/// A4 PDF of a document, with the bundled Noto Sans embedded and subset.
pub struct PdfWriter;

impl PdfWriter {
    pub fn write(doc: &ExportDocument) -> Result<Vec<u8>, ExportError> {
        let fonts = PdfFonts::load()?;
        let pages = PageLayout::lay_out(doc, &fonts);
        PdfRenderer::render(&pages, &fonts, &doc.title)
    }
}
