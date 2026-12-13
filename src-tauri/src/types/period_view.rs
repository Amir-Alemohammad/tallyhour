use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A period for display: ends written `YYYY-MM-DD` plus its label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PeriodView {
    pub start: String,
    pub end: String,
    pub label: String,
}
