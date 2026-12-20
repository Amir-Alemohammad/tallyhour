use serde::{Deserialize, Serialize};
use tallyhour_export::types::{CellTone, ExportOptionKey};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewColumn {
    pub header: String,
    pub right: bool,
    /// Width in percent of the table.
    pub width: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewRow {
    pub cells: Vec<String>,
    /// Style `Strong` or `Total`; the salary-due row is `due` instead.
    pub strong: bool,
    pub due: bool,
    /// One per cell.
    pub tones: Vec<CellTone>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewTable {
    pub title: Option<String>,
    pub header: bool,
    pub columns: Vec<PreviewColumn>,
    pub rows: Vec<PreviewRow>,
    pub note: Option<String>,
}

/// The first page of a PDF as the dialog draws it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PagePreview {
    pub title: String,
    pub period_label: String,
    pub employee: String,
    /// `To: {manager}`, or empty when there is no manager name.
    pub manager_line: String,
    pub filters: Option<String>,
    pub tables: Vec<PreviewTable>,
    /// The two signature labels, or empty when the signature is off.
    pub signature: Vec<String>,
    pub footer: String,
}

/// A PDF is previewed as `page`; every other format as `text`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExportPreview {
    pub file_name: String,
    pub locked: Option<ExportOptionKey>,
    pub page: Option<PagePreview>,
    pub text: Option<String>,
}
