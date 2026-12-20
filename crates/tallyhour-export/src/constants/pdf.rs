pub const PAGE_WIDTH: f32 = 595.28;
pub const PAGE_HEIGHT: f32 = 841.89;
pub const MARGIN: f32 = 48.0;
pub const CONTENT_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
pub const CONTENT_BOTTOM: f32 = PAGE_HEIGHT - MARGIN;

pub const TITLE_SIZE: f32 = 18.0;
pub const BODY_SIZE: f32 = 9.0;
pub const SMALL_SIZE: f32 = 8.0;

pub const ROW_HEIGHT: f32 = 18.0;
/// Baseline of a row's text below the row's top.
pub const ROW_BASELINE: f32 = 12.5;
/// A header row with the first row under it, kept on one page.
pub const HEADER_KEEP_HEIGHT: f32 = 2.0 * ROW_HEIGHT;
pub const CELL_PADDING: f32 = 4.0;
pub const SECTION_GAP: f32 = 18.0;
/// Height of a section's print title line.
pub const SECTION_TITLE_HEIGHT: f32 = 16.0;
/// Space under the page header.
pub const HEADER_GAP: f32 = 22.0;
pub const PERCENT: f32 = 100.0;

/// Height of the title line of the page header.
pub const TITLE_LINE_HEIGHT: f32 = 22.0;
/// Height of each smaller line of the page header.
pub const HEADER_LINE_HEIGHT: f32 = 13.0;
/// Share of the content width the employee and manager lines may use.
pub const HEADER_RIGHT_SHARE: f32 = 0.4;

/// Space above the signature block.
pub const SIGNATURE_TOP_GAP: f32 = 10.0;
pub const SIGNATURE_HEIGHT: f32 = 48.0;
/// Space between the two signature lines.
pub const SIGNATURE_GAP: f32 = 20.0;
/// The signature lines, below the top of the block.
pub const SIGNATURE_LINE_Y: f32 = 30.0;
/// The labels' baseline, below the top of the block.
pub const SIGNATURE_LABEL_Y: f32 = 42.0;

pub const FOOTER_Y: f32 = PAGE_HEIGHT - MARGIN + 18.0;
/// Space kept between the footer text and the page number.
pub const FOOTER_GAP: f32 = 12.0;

pub const INK_TEXT: [u8; 3] = [0x1B, 0x1F, 0x22];
pub const INK_MUTED: [u8; 3] = [0x4D, 0x56, 0x5C];
pub const INK_FAINT: [u8; 3] = [0x6B, 0x74, 0x7A];
pub const INK_RULE: [u8; 3] = [0xEE, 0xF0, 0xF2];
pub const INK_STRONG: [u8; 3] = [0x1B, 0x1F, 0x22];
pub const INK_EXTRA: [u8; 3] = [0x9A, 0x5A, 0x00];
pub const INK_MISSING: [u8; 3] = [0xC2, 0x37, 0x3A];
pub const INK_BAR: [u8; 3] = [0x7D, 0x93, 0xE8];

/// The Salary due row: a larger amount in a taller row under a thick rule.
pub const DUE_SIZE: f32 = 13.0;
pub const DUE_ROW_HEIGHT: f32 = 28.0;
pub const DUE_BASELINE: f32 = 19.0;
pub const DUE_RULE_WIDTH: f32 = 1.5;

pub const ELLIPSIS: char = '…';
pub const MANAGER_PREFIX: &str = "To: ";
pub const FILTERS_PREFIX: &str = "Filters: ";
pub const SIGNATURE_EMPLOYEE: &str = "Employee signature";
pub const SIGNATURE_MANAGER: &str = "Manager approval";
pub const PAGE_NUMBER_PREFIX: &str = "Page";
pub const PAGE_NUMBER_OF: &str = "of";

pub const NOTO_SANS_REGULAR: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Regular.ttf");
pub const NOTO_SANS_BOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSans-Bold.ttf");

/// Width of a table or signature rule, in points.
pub const RULE_WIDTH: f32 = 0.75;
pub const PDF_CREATOR: &str = "Tallyhour";
pub const PDF_PAGE_SIZE_INVALID: &str = "the A4 page size is invalid";

/// Chars the bundled fonts lack, with the char the PDF prints in their place.
pub const PDF_GLYPH_STAND_INS: [(char, char); 1] = [('\u{2212}', '-')];
