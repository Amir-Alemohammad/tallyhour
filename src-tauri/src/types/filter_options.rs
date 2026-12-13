use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A project or tag in a filter picker; `hours` is empty when the period has none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FilterOption {
    pub id: i64,
    pub name: String,
    pub color: Option<String>,
    pub hours: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FilterOptions {
    pub all_hours: String,
    pub projects: Vec<FilterOption>,
    pub tags: Vec<FilterOption>,
}
