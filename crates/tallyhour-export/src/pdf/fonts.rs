use krilla::text::Font;
use krilla::Data;
use skrifa::instance::{LocationRef, Size};
use skrifa::{FontRef, GlyphId, MetadataProvider};

use crate::constants::{NOTO_SANS_BOLD, NOTO_SANS_REGULAR};
use crate::types::{ExportError, FontWeight};

/// The bundled Noto Sans faces: the fonts krilla embeds, and the same bytes read for metrics.
pub struct PdfFonts {
    regular: Font,
    bold: Font,
    regular_metrics: FontRef<'static>,
    bold_metrics: FontRef<'static>,
}

impl PdfFonts {
    pub fn load() -> Result<PdfFonts, ExportError> {
        Ok(PdfFonts {
            regular: Self::embedded(NOTO_SANS_REGULAR)?,
            bold: Self::embedded(NOTO_SANS_BOLD)?,
            regular_metrics: Self::metrics(NOTO_SANS_REGULAR)?,
            bold_metrics: Self::metrics(NOTO_SANS_BOLD)?,
        })
    }

    /// Width of `text` in points at `size`: the sum of its advance widths, without kerning.
    /// A char the font lacks measures as glyph 0.
    pub fn width(&self, text: &str, size: f32, weight: FontWeight) -> f32 {
        let face = match weight {
            FontWeight::Regular => &self.regular_metrics,
            FontWeight::Bold => &self.bold_metrics,
        };
        let charmap = face.charmap();
        let glyphs = face.glyph_metrics(Size::new(size), LocationRef::default());
        text.chars()
            .map(|ch| charmap.map(ch).unwrap_or(GlyphId::NOTDEF))
            .map(|glyph| glyphs.advance_width(glyph).unwrap_or_default())
            .sum()
    }

    /// True when the face of `weight` has a glyph for `ch`.
    pub fn covers(&self, ch: char, weight: FontWeight) -> bool {
        let face = match weight {
            FontWeight::Regular => &self.regular_metrics,
            FontWeight::Bold => &self.bold_metrics,
        };
        face.charmap().map(ch).is_some()
    }

    pub fn font(&self, weight: FontWeight) -> Font {
        match weight {
            FontWeight::Regular => self.regular.clone(),
            FontWeight::Bold => self.bold.clone(),
        }
    }

    fn embedded(bytes: &'static [u8]) -> Result<Font, ExportError> {
        Font::new(Data::from(bytes), 0)
            .ok_or_else(|| ExportError::Pdf("the bundled font is unreadable".to_string()))
    }

    fn metrics(bytes: &'static [u8]) -> Result<FontRef<'static>, ExportError> {
        FontRef::new(bytes).map_err(|error| ExportError::Pdf(error.to_string()))
    }
}
