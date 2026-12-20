use crate::constants::{SHEET_SUMMARY, SUMMARY_KINDS};
use crate::document::SummaryTable;
use crate::types::{ExportDocument, SectionKind, Table};

/// The worksheets of a document: the summary always first, then each remaining section.
pub struct SheetList;

impl SheetList {
    pub fn of(document: &ExportDocument) -> Vec<(String, Table)> {
        let mut sheets = vec![(
            SHEET_SUMMARY.to_string(),
            SummaryTable::with_captions(document),
        )];
        sheets.extend(
            document
                .sections
                .iter()
                .filter(|section| !Self::in_summary(section.kind))
                .map(|section| (section.sheet.clone(), section.table.clone())),
        );
        sheets
    }

    /// Hours, pay and settings rows are merged into the summary sheet.
    fn in_summary(kind: SectionKind) -> bool {
        SUMMARY_KINDS.contains(&kind)
    }
}
