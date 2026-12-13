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
}
