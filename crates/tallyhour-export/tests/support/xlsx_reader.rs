use std::io::{Cursor, Read};

use zip::ZipArchive;

/// One cell read back from a sheet; a shared string is resolved to its text.
#[derive(Debug, Clone, PartialEq)]
pub struct XlsxCell {
    pub shared_string: bool,
    pub value: String,
}

/// Reads an XLSX package back with `zip`, enough to assert on what a writer stored.
pub struct XlsxReader;

impl XlsxReader {
    pub fn sheet_names(bytes: &[u8]) -> Vec<String> {
        Self::attribute_values(&Self::part(bytes, "xl/workbook.xml"), "<sheet ", "name")
    }

    /// `sheet` is 1-based, `at` an A1 reference such as `C2`.
    pub fn cell(bytes: &[u8], sheet: usize, at: &str) -> XlsxCell {
        let xml = Self::sheet_xml(bytes, sheet);
        let rest = Self::cell_xml(&xml, sheet, at);
        let tag = &rest[..rest.find('>').unwrap()];
        let shared_string = tag.contains("t=\"s\"");
        // A blank cell is self-closing (`<c r="B7" s="3"/>`), so it has no `<v>` of its own.
        let raw = if tag.ends_with('/') {
            String::new()
        } else {
            Self::between(rest, "<v>", "</v>").unwrap_or_default()
        };
        let value = if shared_string {
            Self::shared_strings(bytes)[raw.parse::<usize>().unwrap()].clone()
        } else {
            raw
        };
        XlsxCell {
            shared_string,
            value,
        }
    }

    /// The 1-based row whose column A holds the shared string `text`.
    pub fn find(bytes: &[u8], sheet: usize, text: &str) -> Option<u32> {
        let xml = Self::sheet_xml(bytes, sheet);
        let strings = Self::shared_strings(bytes);
        xml.split("<c r=\"A").skip(1).find_map(|chunk| {
            let row: u32 = chunk[..chunk.find('"')?].parse().ok()?;
            let tag = &chunk[..chunk.find('>')?];
            let index: usize = Self::between(chunk, "<v>", "</v>")?.parse().ok()?;
            (tag.contains("t=\"s\"") && strings[index] == text).then_some(row)
        })
    }

    /// The number format code a cell is bound to: its `s=` index into `cellXfs`, that entry's
    /// `numFmtId`, then the `numFmt` with that id.
    pub fn number_format(bytes: &[u8], sheet: usize, at: &str) -> String {
        let xml = Self::sheet_xml(bytes, sheet);
        let rest = Self::cell_xml(&xml, sheet, at);
        let tag = &rest[..rest.find('>').unwrap()];
        let style: usize = Self::between(tag, " s=\"", "\"")
            .map(|index| index.parse().unwrap())
            .unwrap_or_default();
        let styles = Self::styles(bytes);
        let cell_xfs = Self::between(&styles, "<cellXfs", "</cellXfs>").expect("no cellXfs");
        let format_id = &Self::attribute_values(&cell_xfs, "<xf ", "numFmtId")[style];
        let ids = Self::attribute_values(&styles, "<numFmt ", "numFmtId");
        let codes = Self::attribute_values(&styles, "<numFmt ", "formatCode");
        let index = ids
            .iter()
            .position(|id| id == format_id)
            .unwrap_or_else(|| panic!("no custom numFmt {format_id} for {at}"));
        codes[index].clone()
    }

    pub fn styles(bytes: &[u8]) -> String {
        Self::part(bytes, "xl/styles.xml")
    }

    fn sheet_xml(bytes: &[u8], sheet: usize) -> String {
        Self::part(bytes, &format!("xl/worksheets/sheet{sheet}.xml"))
    }

    /// The sheet XML from the opening tag of cell `at` on.
    fn cell_xml<'a>(xml: &'a str, sheet: usize, at: &str) -> &'a str {
        let open = format!("<c r=\"{at}\"");
        let start = xml
            .find(&open)
            .unwrap_or_else(|| panic!("no cell {at} on sheet {sheet}"));
        &xml[start..]
    }

    fn shared_strings(bytes: &[u8]) -> Vec<String> {
        Self::part(bytes, "xl/sharedStrings.xml")
            .split("<si>")
            .skip(1)
            .map(|item| {
                let text = &item[item.find("<t").unwrap()..];
                let text = &text[text.find('>').unwrap() + 1..];
                Self::unescape(&text[..text.find("</t>").unwrap()])
            })
            .collect()
    }

    fn part(bytes: &[u8], name: &str) -> String {
        let mut archive = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut text = String::new();
        archive
            .by_name(name)
            .unwrap_or_else(|_| panic!("no part {name}"))
            .read_to_string(&mut text)
            .unwrap();
        text
    }

    fn attribute_values(xml: &str, element: &str, attribute: &str) -> Vec<String> {
        let marker = format!("{attribute}=\"");
        xml.split(element)
            .skip(1)
            .filter_map(|chunk| {
                let tag = &chunk[..chunk.find('>')?];
                Self::between(tag, &marker, "\"")
            })
            .map(|value| Self::unescape(&value))
            .collect()
    }

    fn between(text: &str, open: &str, close: &str) -> Option<String> {
        let start = text.find(open)? + open.len();
        let end = text[start..].find(close)? + start;
        Some(text[start..end].to_string())
    }

    fn unescape(text: &str) -> String {
        text.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")
    }
}
