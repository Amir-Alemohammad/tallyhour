use tallyhour_core::types::{Currency, Period};

use super::{ReportKind, Row, Section, SectionKind};

/// A report ready for any writer: header facts plus its sections in print order.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportDocument {
    pub kind: ReportKind,
    pub title: String,
    pub period: Period,
    pub period_label: String,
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
}
