use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::EntryView;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HourSlotView {
    pub from: String,
    pub to: String,
}

/// How far a running block may still grow inside the window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct LiveGrowth {
    pub visible_minutes: i64,
    pub limit_minutes: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalendarBlockView {
    pub entry: EntryView,
    pub label: String,
    pub sub: String,
    pub top: i64,
    pub height: i64,
    pub column: u32,
    pub columns: u32,
    pub cut_top: bool,
    pub cut_bottom: bool,
    pub live: Option<LiveGrowth>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalendarDayView {
    pub date: String,
    pub label: String,
    pub long_label: String,
    pub today: bool,
    pub finished_minutes: i64,
    pub total_label: String,
    pub blocks: Vec<CalendarBlockView>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CalendarWeekView {
    pub offset: i32,
    pub label: String,
    pub window_minutes: i64,
    pub hours: Vec<HourSlotView>,
    pub days: Vec<CalendarDayView>,
    pub as_of_utc_ms: i64,
}
