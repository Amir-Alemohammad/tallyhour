use serde::{Deserialize, Serialize};

use super::ids::{EntryId, ProjectId, TagId};
use crate::constants::{MILLIS_PER_MINUTE, MILLIS_PER_MINUTE_HALF};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TimeEntry {
    pub id: EntryId,
    pub description: String,
    pub project_id: Option<ProjectId>,
    pub billable: bool,
    pub tag_ids: Vec<TagId>,
    pub start_utc_ms: i64,
    pub end_utc_ms: Option<i64>,
}

/// The fields of an entry before it has an id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntryDraft {
    pub description: String,
    pub project_id: Option<ProjectId>,
    pub billable: bool,
    pub tag_ids: Vec<TagId>,
    pub start_utc_ms: i64,
    pub end_utc_ms: Option<i64>,
}

impl TimeEntry {
    /// Whole minutes, half up. `None` while the entry is running.
    pub fn minutes(&self) -> Option<i64> {
        self.end_utc_ms.map(|end| {
            (end - self.start_utc_ms + MILLIS_PER_MINUTE_HALF).div_euclid(MILLIS_PER_MINUTE)
        })
    }
}
