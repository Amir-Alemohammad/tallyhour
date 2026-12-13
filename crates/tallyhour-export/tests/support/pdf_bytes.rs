use std::collections::BTreeSet;
use std::io::Read;

use flate2::read::ZlibDecoder;

/// Reads facts straight from produced PDF bytes, without a PDF parser.
pub struct PdfBytes;

impl PdfBytes {
    const PAGE_OBJECT: &'static [u8] = b"/Type/Page";
    const BASE_FONT: &'static [u8] = b"/BaseFont/";
    const STREAM_START: &'static [u8] = b"stream\n";
    const STREAM_END: &'static [u8] = b"endstream";

    pub fn is_pdf(bytes: &[u8]) -> bool {
        bytes.starts_with(b"%PDF-") && bytes.trim_ascii_end().ends_with(b"%%EOF")
    }

    pub fn contains(bytes: &[u8], needle: &[u8]) -> bool {
        Self::find(bytes, needle).is_some()
    }

    /// The page objects: `/Type/Page` not followed by `s` (that is the page tree).
    pub fn page_count(bytes: &[u8]) -> usize {
        let len = Self::PAGE_OBJECT.len();
        bytes
            .windows(len + 1)
            .filter(|window| window[..len] == *Self::PAGE_OBJECT && window[len] != b's')
            .count()
    }

    /// The embedded font names, without the six-letter subset tag (`ABCDEF+`).
    pub fn base_fonts(bytes: &[u8]) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        let mut rest = bytes;
        while let Some(at) = Self::find(rest, Self::BASE_FONT) {
            rest = &rest[at + Self::BASE_FONT.len()..];
            let end = rest
                .iter()
                .position(|byte| matches!(byte, b'/' | b' ' | b'>' | b'\n'))
                .unwrap_or(rest.len());
            let name = String::from_utf8_lossy(&rest[..end]).into_owned();
            names.insert(
                name.split_once('+')
                    .map_or(name.clone(), |(_, base)| base.to_string()),
            );
        }
        names
    }

    /// Every stream that inflates, joined as text: the page content streams among them.
    pub fn inflated_streams(bytes: &[u8]) -> String {
        let mut text = String::new();
        let mut rest = bytes;
        while let Some(at) = Self::find(rest, Self::STREAM_START) {
            rest = &rest[at + Self::STREAM_START.len()..];
            let end = Self::find(rest, Self::STREAM_END).unwrap_or(rest.len());
            let mut inflated = Vec::new();
            if ZlibDecoder::new(&rest[..end])
                .read_to_end(&mut inflated)
                .is_ok()
            {
                text.push_str(&String::from_utf8_lossy(&inflated));
                text.push('\n');
            }
            rest = &rest[(end + Self::STREAM_END.len()).min(rest.len())..];
        }
        text
    }

    fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
        bytes
            .windows(needle.len())
            .position(|window| window == needle)
    }
}
