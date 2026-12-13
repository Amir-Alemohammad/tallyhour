/// Reads facts straight from produced PDF bytes, without a PDF parser.
pub struct PdfBytes;

impl PdfBytes {
    const PAGE_OBJECT: &'static [u8] = b"/Type/Page";

    pub fn is_pdf(bytes: &[u8]) -> bool {
        bytes.starts_with(b"%PDF-") && bytes.trim_ascii_end().ends_with(b"%%EOF")
    }

    pub fn contains(bytes: &[u8], needle: &[u8]) -> bool {
        bytes.windows(needle.len()).any(|window| window == needle)
    }

    /// The page objects: `/Type/Page` not followed by `s` (that is the page tree).
    pub fn page_count(bytes: &[u8]) -> usize {
        let len = Self::PAGE_OBJECT.len();
        bytes
            .windows(len + 1)
            .filter(|window| window[..len] == *Self::PAGE_OBJECT && window[len] != b's')
            .count()
    }
}
