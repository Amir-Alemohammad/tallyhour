use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A finished restore: the name of the copy of the old data, and the toast that says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RestoreDone {
    pub safety_copy: String,
    pub message: String,
}
