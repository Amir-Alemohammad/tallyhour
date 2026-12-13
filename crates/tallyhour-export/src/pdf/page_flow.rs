use crate::constants::{
    CONTENT_BOTTOM, FOOTER_Y, MARGIN, PAGE_NUMBER_OF, PAGE_NUMBER_PREFIX, PAGE_WIDTH, SMALL_SIZE,
};
use crate::pdf::PdfFonts;
use crate::types::{FontWeight, Ink, LaidPage, PlacedRule, PlacedText, TextStyle};

/// The pages laid out so far and the cursor `y`, the top of the next free line on the last page.
pub struct PageFlow<'a> {
    fonts: &'a PdfFonts,
    pages: Vec<LaidPage>,
    y: f32,
}

impl<'a> PageFlow<'a> {
    pub fn new(fonts: &'a PdfFonts) -> PageFlow<'a> {
        PageFlow {
            fonts,
            pages: vec![LaidPage::default()],
            y: MARGIN,
        }
    }

    pub fn fonts(&self) -> &'a PdfFonts {
        self.fonts
    }

    pub fn y(&self) -> f32 {
        self.y
    }

    /// Starts a new page when `height` does not fit above the bottom margin; true when it did.
    pub fn ensure(&mut self, height: f32) -> bool {
        if self.y + height <= CONTENT_BOTTOM {
            return false;
        }
        self.pages.push(LaidPage::default());
        self.y = MARGIN;
        true
    }

    pub fn advance(&mut self, dy: f32) {
        self.y += dy;
    }

    /// Places `text` with its left edge at `x` and its baseline at `y`.
    pub fn text(&mut self, x: f32, y: f32, style: TextStyle, text: String) {
        self.page().texts.push(PlacedText::new(x, y, style, text));
    }

    /// Places `text` so that it ends at `right`.
    pub fn text_right(&mut self, right: f32, y: f32, style: TextStyle, text: String) {
        let width = self.fonts.width(&text, style.size, style.weight);
        self.text(right - width, y, style, text);
    }

    pub fn rule(&mut self, x1: f32, x2: f32, y: f32, ink: Ink) {
        self.page().rules.push(PlacedRule { x1, x2, y, ink });
    }

    /// The pages, each with `footer` on the left and `Page {n} of {m}` on the right.
    pub fn finish(mut self, footer: &str) -> Vec<LaidPage> {
        let style = TextStyle {
            size: SMALL_SIZE,
            weight: FontWeight::Regular,
            ink: Ink::Faint,
        };
        let count = self.pages.len();
        let fonts = self.fonts;
        for (index, page) in self.pages.iter_mut().enumerate() {
            let number = format!(
                "{PAGE_NUMBER_PREFIX} {} {PAGE_NUMBER_OF} {count}",
                index + 1
            );
            let x = PAGE_WIDTH - MARGIN - fonts.width(&number, style.size, style.weight);
            page.texts
                .push(PlacedText::new(MARGIN, FOOTER_Y, style, footer.to_string()));
            page.texts.push(PlacedText::new(x, FOOTER_Y, style, number));
        }
        self.pages
    }

    fn page(&mut self) -> &mut LaidPage {
        self.pages
            .last_mut()
            .expect("a flow always holds at least one page")
    }
}
