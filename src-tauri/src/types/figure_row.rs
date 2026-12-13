use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One labelled figure of a preview dialog, both sides already formatted by Rust.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FigureRow {
    pub label: String,
    pub value: String,
}
