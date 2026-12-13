use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// What an import wrote, with the toast that says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ImportDone {
    pub entries: u32,
    pub message: String,
}
