use serde::{Deserialize, Serialize};

/// The option checkboxes of the export dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
pub struct ExportOptions {
    pub salary: bool,
    pub groups: bool,
    pub entries: bool,
    pub signature: bool,
}

/// One option checkbox; a report kind can lock one of them on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum ExportOptionKey {
    Salary,
    Groups,
    Entries,
    Signature,
}
