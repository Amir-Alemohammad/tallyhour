use tallyhour_export::constants::ROW_HEIGHT;
use tallyhour_export::types::{LaidPage, PlacedText};

/// Finds placed text on laid-out pages.
pub struct LaidText;

impl LaidText {
    /// The first text equal to `text`, with the index of its page.
    pub fn find<'a>(pages: &'a [LaidPage], text: &str) -> Option<(usize, &'a PlacedText)> {
        pages.iter().enumerate().find_map(|(index, page)| {
            page.texts
                .iter()
                .find(|placed| placed.text == text)
                .map(|placed| (index, placed))
        })
    }

    /// The right-most text on the row `rows_down` rows below the one labelled `label`,
    /// as tall as `ROW_HEIGHT`.
    pub fn row_value<'a>(
        pages: &'a [LaidPage],
        label: &str,
        rows_down: usize,
    ) -> Option<&'a PlacedText> {
        let (index, label) = Self::find(pages, label)?;
        let y = label.y + ROW_HEIGHT * rows_down as f32;
        pages[index]
            .texts
            .iter()
            .filter(|placed| (placed.y - y).abs() < 0.01)
            .max_by(|a, b| a.x.total_cmp(&b.x))
    }
}
