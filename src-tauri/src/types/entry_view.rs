use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EntryView {
    pub id: i64,
    pub description: String,
    pub project_id: Option<i64>,
    pub project_name: String,
    pub project_color: String,
    pub tag_ids: Vec<i64>,
    pub tag_names: Vec<String>,
    pub billable: bool,
    pub start_utc_ms: i64,
    pub end_utc_ms: Option<i64>,
    pub date: String,
    pub from: String,
    pub to: Option<String>,
    pub minutes: Option<i64>,
    pub range_label: String,
    pub duration_label: String,
}
