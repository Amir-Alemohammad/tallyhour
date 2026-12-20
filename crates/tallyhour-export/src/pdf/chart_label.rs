use tallyhour_core::constants::LABEL_RANGE_SEPARATOR;

use crate::pdf::{PdfFonts, TextFit};
use crate::types::TextStyle;

/// Fits a week label into a slot: one line, else two split after the range separator, else cut with `…`.
pub struct ChartLabel;

impl ChartLabel {
    pub fn lines(fonts: &PdfFonts, text: &str, style: TextStyle, max_width: f32) -> Vec<String> {
        let width = |line: &str| fonts.width(line, style.size, style.weight);
        if width(text) <= max_width {
            return vec![text.to_string()];
        }
        let parts: Vec<&str> = match text.split_once(LABEL_RANGE_SEPARATOR) {
            Some((head, tail)) => {
                let head_end = head.len() + LABEL_RANGE_SEPARATOR.len();
                vec![&text[..head_end], tail]
            }
            None => vec![text],
        };
        parts
            .into_iter()
            .map(|part| TextFit::fit(fonts, part, style.size, style.weight, max_width))
            .collect()
    }
}
