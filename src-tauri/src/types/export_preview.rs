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

/// One week of the weekly chart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewBar {
    pub label: String,
    /// The week's hours as the PDF prints them.
    pub value: String,
    /// Height in percent of the tallest week; 0 for a week without hours.
    pub percent: u8,
}

/// The weekly report's weeks drawn as bars, with the period total under them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewChart {
    pub bars: Vec<PreviewBar>,
    pub total_label: String,
    pub total: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PreviewTable {
    pub title: Option<String>,
    pub header: bool,
    pub columns: Vec<PreviewColumn>,
    pub rows: Vec<PreviewRow>,
    pub note: Option<String>,
    /// When set, the table is drawn as this chart and its rows are not.
    pub chart: Option<PreviewChart>,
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
