use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::day_group_view::DayGroupView;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct RecentEntries {
    pub days: Vec<DayGroupView>,
    pub day_count: u32,
    pub has_more: bool,
}
