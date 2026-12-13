use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A tag on the Tags tab with the number of entries using it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct TagRowView {
    pub id: i64,
    pub name: String,
    pub entry_count: i64,
}
