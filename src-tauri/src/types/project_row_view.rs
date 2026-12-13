use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One row of the Projects screen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProjectRowView {
    pub id: i64,
    pub name: String,
    pub color: String,
    pub billable_default: bool,
    pub archived: bool,
    pub estimate_hours: Option<i64>,
    pub month_minutes: i64,
    pub month_label: String,
    pub estimate_percent: Option<u32>,
    pub estimate_label: Option<String>,
}
