use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::StatusTone;

/// One bar of the report chart; `height_percent` is a share of the tallest bar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChartBarView {
    pub label: String,
    pub tip: String,
    pub height_percent: String,
    pub tone: StatusTone,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ChartView {
    pub title: String,
    pub target: String,
    pub target_percent: String,
    pub bars: Vec<ChartBarView>,
    pub ticks: Vec<String>,
}
