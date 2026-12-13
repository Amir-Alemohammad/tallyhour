use std::collections::BTreeSet;
use std::io::Read;

use flate2::read::ZlibDecoder;

/// Reads facts straight from produced PDF bytes, without a PDF parser.
pub struct PdfBytes;

impl PdfBytes {
    const PAGE_OBJECT: &'static [u8] = b"/Type/Page";
    const BASE_FONT: &'static [u8] = b"/BaseFont/";
    const STREAM_KEYWORD: &'static [u8] = b"stream";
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
    /// The `stream` keyword may end with `\r\n` or `\n`.
    pub fn inflated_streams(bytes: &[u8]) -> String {
        let mut text = String::new();
        let mut rest = bytes;
        while let Some(at) = Self::find(rest, Self::STREAM_KEYWORD) {
            rest = &rest[at + Self::STREAM_KEYWORD.len()..];
            rest = rest.strip_prefix(b"\r").unwrap_or(rest);
            let Some(data) = rest.strip_prefix(b"\n") else {
                continue;
            };
            rest = data;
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

    /// The fill colour in force at each text object (`BT`), in drawing order, as
    /// `r g b rg`: the last fill operator set before that `BT`.
    pub fn text_fills(bytes: &[u8]) -> Vec<String> {
        let content = Self::inflated_streams(bytes);
        let mut fill = String::new();
        let mut fills = Vec::new();
        for line in content.lines() {
            let words: Vec<&str> = line.split_whitespace().collect();
            if words.last() == Some(&"rg") && words.len() >= 4 {
                fill = words[words.len() - 4..].join(" ");
            }
            if words.first() == Some(&"BT") {
                fills.push(fill.clone());
            }
        }
        fills
    }

    fn find(bytes: &[u8], needle: &[u8]) -> Option<usize> {
        bytes
            .windows(needle.len())
            .position(|window| window == needle)
    }
}
