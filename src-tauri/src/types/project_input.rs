use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// The project dialog's fields; the estimate is the typed text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectInput {
    pub name: String,
    pub color: String,
    pub billable_default: bool,
    pub estimate_hours: String,
}
