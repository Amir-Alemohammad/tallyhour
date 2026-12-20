use krilla::color::rgb;
use krilla::geom::{PathBuilder, Point};
use krilla::metadata::Metadata;
use krilla::page::PageSettings;
use krilla::paint::{Fill, Paint, Stroke};
use krilla::surface::Surface;
use krilla::text::TextDirection;
use krilla::Document;

use crate::constants::{PAGE_HEIGHT, PAGE_WIDTH, PDF_CREATOR, PDF_PAGE_SIZE_INVALID};
use crate::pdf::PdfFonts;
use crate::types::{ExportError, Ink, LaidPage, PlacedBox, PlacedRule, PlacedText};

/// Draws laid-out pages into a PDF. Coordinates are points from the top-left corner,
/// as krilla expects and as the layout places them.
pub struct PdfRenderer;

impl PdfRenderer {
    pub fn render(
        pages: &[LaidPage],
        fonts: &PdfFonts,
        title: &str,
    ) -> Result<Vec<u8>, ExportError> {
        let mut document = Document::new();
        document.set_metadata(
            Metadata::default()
                .title(title.to_string())
                .creator(PDF_CREATOR.to_string()),
        );
        for page in pages {
            Self::page(&mut document, page, fonts)?;
        }
        document
            .finish()
            .map_err(|error| ExportError::Pdf(error.to_string()))
    }

    fn page(document: &mut Document, page: &LaidPage, fonts: &PdfFonts) -> Result<(), ExportError> {
        let settings = PageSettings::from_wh(PAGE_WIDTH, PAGE_HEIGHT)
            .ok_or_else(|| ExportError::Pdf(PDF_PAGE_SIZE_INVALID.to_string()))?;
        let mut pdf_page = document.start_page_with(settings);
        let mut surface = pdf_page.surface();
        for placed in &page.boxes {
            Self::fill(&mut surface, placed);
        }
        for rule in &page.rules {
            Self::rule(&mut surface, rule);
        }
        for text in &page.texts {
            Self::text(&mut surface, text, fonts);
        }
        surface.finish();
        pdf_page.finish();
        Ok(())
    }

    fn text(surface: &mut Surface, placed: &PlacedText, fonts: &PdfFonts) {
        surface.set_stroke(None);
        surface.set_fill(Some(Fill {
            paint: Self::paint(placed.ink),
            ..Fill::default()
        }));
        surface.draw_text(
            Point::from_xy(placed.x, placed.y),
            fonts.font(placed.weight),
            placed.size,
            &placed.text,
            false,
            TextDirection::Auto,
        );
    }

    /// A box without area yields no path and is skipped.
    fn fill(surface: &mut Surface, placed: &PlacedBox) {
        let mut builder = PathBuilder::new();
        builder.move_to(placed.x, placed.y);
        builder.line_to(placed.x + placed.width, placed.y);
        builder.line_to(placed.x + placed.width, placed.y + placed.height);
        builder.line_to(placed.x, placed.y + placed.height);
        builder.close();
        let Some(path) = builder.finish() else {
            return;
        };
        surface.set_stroke(None);
        surface.set_fill(Some(Fill {
            paint: Self::paint(placed.ink),
            ..Fill::default()
        }));
        surface.draw_path(&path);
    }

    /// A degenerate rule that yields no path is skipped; it has nothing to draw.
    fn rule(surface: &mut Surface, rule: &PlacedRule) {
        let mut builder = PathBuilder::new();
        builder.move_to(rule.x1, rule.y);
        builder.line_to(rule.x2, rule.y);
        let Some(path) = builder.finish() else {
            return;
        };
        surface.set_fill(None);
        surface.set_stroke(Some(Stroke {
            paint: Self::paint(rule.ink),
            width: rule.width,
            ..Stroke::default()
        }));
        surface.draw_path(&path);
    }

    fn paint(ink: Ink) -> Paint {
        let [red, green, blue] = ink.rgb();
        rgb::Color::new(red, green, blue).into()
    }
}
