use serde::{Deserialize, Serialize};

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
