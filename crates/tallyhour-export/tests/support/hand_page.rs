use tallyhour_export::pdf::{PdfFonts, PdfRenderer};
use tallyhour_export::types::{FontWeight, Ink, LaidPage, PlacedRule, PlacedText, TextStyle};

/// Hand-built pages rendered straight through `PdfRenderer`, without the layout.
pub struct HandPage;

impl HandPage {
    pub fn text(weight: FontWeight, ink: Ink, y: f32, text: &str) -> PlacedText {
        let style = TextStyle {
            size: 9.0,
            weight,
            ink,
        };
        PlacedText::new(48.0, y, style, text.to_string())
    }

    pub fn rule(x1: f32, x2: f32, ink: Ink) -> PlacedRule {
        PlacedRule {
            x1,
            x2,
            y: 120.0,
            ink,
            width: 0.75,
        }
    }

    pub fn render(texts: Vec<PlacedText>, rules: Vec<PlacedRule>) -> Vec<u8> {
        PdfRenderer::render(
            &[LaidPage {
                texts,
                rules,
                ..LaidPage::default()
            }],
            &PdfFonts::load().unwrap(),
            "Hand page",
        )
        .unwrap()
    }
}
