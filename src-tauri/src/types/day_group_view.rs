use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::entry_view::EntryView;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DayGroupView {
    pub date: String,
    pub label: String,
    pub total_minutes: i64,
    pub total_label: String,
    pub entries: Vec<EntryView>,
}
