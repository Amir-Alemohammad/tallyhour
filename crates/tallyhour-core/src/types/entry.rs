use serde::{Deserialize, Serialize};

use super::ids::{EntryId, ProjectId, TagId};
use crate::constants::MILLIS_PER_SECOND;
use crate::duration::DurationFormat;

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
        self.end_utc_ms
            .map(|end| DurationFormat::minutes_of(end - self.start_utc_ms))
    }

    /// Whole seconds, floored. `None` while the entry is running.
    pub fn seconds(&self) -> Option<i64> {
        self.end_utc_ms
            .map(|end| (end - self.start_utc_ms).max(0) / MILLIS_PER_SECOND)
    }
}
