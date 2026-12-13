use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeeklyCellView {
    pub text: String,
    /// True for a zero cell, which the table mutes.
    pub empty: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeeklyRowView {
    pub key: String,
    pub name: String,
    pub color: String,
    pub cells: Vec<WeeklyCellView>,
    pub total: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WeeklyView {
    pub columns: Vec<String>,
    pub rows: Vec<WeeklyRowView>,
    pub totals: Vec<String>,
    pub total: String,
}
