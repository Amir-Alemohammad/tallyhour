use crate::constants::{
    CONTENT_BOTTOM, FOOTER_GAP, FOOTER_Y, MARGIN, PAGE_NUMBER_OF, PAGE_NUMBER_PREFIX, PAGE_WIDTH,
    RULE_WIDTH, SMALL_SIZE,
};
use crate::pdf::{PdfFonts, PdfText, TextFit};
use crate::types::{FontWeight, Ink, LaidPage, PlacedBox, PlacedRule, PlacedText, TextStyle};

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
        let text = PdfText::printable(&text).into_owned();
        self.page().texts.push(PlacedText::new(x, y, style, text));
    }

    /// Places `text` so that it ends at `right`.
    pub fn text_right(&mut self, right: f32, y: f32, style: TextStyle, text: String) {
        let text = PdfText::printable(&text).into_owned();
        let x = Self::right_aligned(self.fonts, right, style, &text);
        self.text(x, y, style, text);
    }

    /// Places `text` so that it is centred on `center`.
    pub fn text_centered(&mut self, center: f32, y: f32, style: TextStyle, text: String) {
        let text = PdfText::printable(&text).into_owned();
        let x = center - self.fonts.width(&text, style.size, style.weight) / 2.0;
        self.text(x, y, style, text);
    }

    /// A filled rectangle with its top-left corner at `x`, `y`.
    pub fn fill_box(&mut self, x: f32, y: f32, width: f32, height: f32, ink: Ink) {
        self.page().boxes.push(PlacedBox {
            x,
            y,
            width,
            height,
            ink,
        });
    }

    /// An ordinary hairline.
    pub fn rule(&mut self, x1: f32, x2: f32, y: f32, ink: Ink) {
        self.thick_rule(x1, x2, y, ink, RULE_WIDTH);
    }

    /// A rule `width` points thick.
    pub fn thick_rule(&mut self, x1: f32, x2: f32, y: f32, ink: Ink, width: f32) {
        self.page().rules.push(PlacedRule {
            x1,
            x2,
            y,
            ink,
            width,
        });
    }

    /// The pages, each with `footer` on the left, cut short of the page number, and
    /// `Page {n} of {m}` on the right.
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
            let x = Self::right_aligned(fonts, PAGE_WIDTH - MARGIN, style, &number);
            let room = x - MARGIN - FOOTER_GAP;
            let fitted = TextFit::fit(fonts, footer, style.size, style.weight, room);
            page.texts
                .push(PlacedText::new(MARGIN, FOOTER_Y, style, fitted));
            page.texts.push(PlacedText::new(x, FOOTER_Y, style, number));
        }
        self.pages
    }

    /// The left edge that makes `text` end at `right`.
    fn right_aligned(fonts: &PdfFonts, right: f32, style: TextStyle, text: &str) -> f32 {
        right - fonts.width(text, style.size, style.weight)
    }

    fn page(&mut self) -> &mut LaidPage {
        self.pages
            .last_mut()
            .expect("a flow always holds at least one page")
    }
}
