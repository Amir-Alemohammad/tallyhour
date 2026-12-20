use std::borrow::Cow;

use crate::constants::PDF_GLYPH_STAND_INS;

/// Text as the PDF prints it: chars the bundled fonts lack become their stand-ins.
pub struct PdfText;

impl PdfText {
    /// `text` with each char of `PDF_GLYPH_STAND_INS` replaced; borrowed when none occurs.
    pub fn printable(text: &str) -> Cow<'_, str> {
        if !text.chars().any(|ch| Self::stand_in(ch).is_some()) {
            return Cow::Borrowed(text);
        }
        Cow::Owned(
            text.chars()
                .map(|ch| Self::stand_in(ch).unwrap_or(ch))
                .collect(),
        )
    }

    fn stand_in(ch: char) -> Option<char> {
        PDF_GLYPH_STAND_INS
            .iter()
            .find(|(missing, _)| *missing == ch)
            .map(|(_, stand_in)| *stand_in)
    }
}
