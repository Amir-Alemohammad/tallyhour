use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::EntryView;

/// One line of the Detailed tab. `duration` is the rounded time; `entry` keeps its own labels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DetailRowView {
    pub entry: EntryView,
    pub date: String,
    pub description: String,
    pub description_muted: bool,
    pub tags: String,
    pub duration: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DetailPage {
    pub rows: Vec<DetailRowView>,
    pub total_count: u32,
    pub count_label: String,
    pub has_more: bool,
}
