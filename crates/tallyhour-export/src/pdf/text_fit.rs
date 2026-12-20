use crate::constants::ELLIPSIS;
use crate::pdf::{PdfFonts, PdfText};
use crate::types::FontWeight;

/// Cuts one line of text to a width.
pub struct TextFit;

impl TextFit {
    /// The text unchanged when it fits, else its longest prefix of whole chars plus `…` that fits.
    /// Chars the fonts lack print as their stand-ins; line breaks become spaces; nothing is left when even `…` does not fit.
    pub fn fit(
        fonts: &PdfFonts,
        text: &str,
        size: f32,
        weight: FontWeight,
        max_width: f32,
    ) -> String {
        let line = Self::one_line(text);
        if fonts.width(&line, size, weight) <= max_width {
            return line;
        }
        let room = max_width - fonts.width(&ELLIPSIS.to_string(), size, weight);
        if room < 0.0 {
            return String::new();
        }
        let mut used = 0.0;
        let mut cut: String = line
            .chars()
            .take_while(|ch| {
                used += fonts.width(&ch.to_string(), size, weight);
                used <= room
            })
            .collect();
        cut.push(ELLIPSIS);
        cut
    }

    fn one_line(text: &str) -> String {
        PdfText::printable(text)
            .replace("\r\n", " ")
            .replace(['\n', '\r'], " ")
    }
}
