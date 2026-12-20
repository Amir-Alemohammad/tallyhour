use tallyhour_core::types::{Currency, Period};

use super::{ReportKind, Row, Section, SectionKind, Table};
use crate::document::SheetList;

/// A report ready for any writer: header facts plus its sections in print order.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportDocument {
    pub kind: ReportKind,
    pub title: String,
    pub period: Period,
    pub period_label: String,
    pub zone_label: String,
    pub zone_name: String,
    pub employee: String,
    pub manager: String,
    pub filters: Option<String>,
    pub currency: Currency,
    pub info: Vec<Row>,
    pub sections: Vec<Section>,
    pub signature: bool,
    pub footer: String,
}

impl ExportDocument {
    pub fn section(&self, kind: SectionKind) -> Option<&Section> {
        self.sections.iter().find(|section| section.kind == kind)
    }

    /// The sections the PDF prints, in print order.
    pub fn printed_sections(&self) -> impl Iterator<Item = &Section> {
        self.sections.iter().filter(|section| section.is_printed())
    }

    /// Worksheet name and table of each sheet, `Summary` first (see `SheetList`).
    pub fn sheets(&self) -> Vec<(String, Table)> {
        SheetList::of(self)
    }
}
