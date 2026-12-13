use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::types::EntryView;
use tallyhour_core::types::entry::{EntryDraft, TimeEntry};
use tallyhour_core::types::ids::{ProjectId, TagId};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct EntryFields {
    pub description: String,
    pub project_id: Option<i64>,
    pub tag_ids: Vec<i64>,
    pub billable: bool,
}

impl EntryFields {
    /// The draft for these fields over the given times; the description is trimmed.
    pub fn draft(&self, start_utc_ms: i64, end_utc_ms: Option<i64>) -> EntryDraft {
        EntryDraft {
            description: self.description.trim().to_string(),
            project_id: self.project_id.map(ProjectId),
            billable: self.billable,
            tag_ids: self.tag_ids.iter().copied().map(TagId).collect(),
            start_utc_ms,
            end_utc_ms,
        }
    }

    /// An empty billable entry with no project or tags (the UI's `EMPTY_DRAFT`).
    pub fn blank() -> EntryFields {
        EntryFields {
            description: String::new(),
            project_id: None,
            tag_ids: Vec::new(),
            billable: true,
        }
    }

    pub fn of_entry(entry: &TimeEntry) -> EntryFields {
        EntryFields {
            description: entry.description.clone(),
            project_id: entry.project_id.map(|id| id.0),
            tag_ids: entry.tag_ids.iter().map(|id| id.0).collect(),
            billable: entry.billable,
        }
    }

    /// The editable fields of a view, as the UI sends them back (Undo, edit dialog).
    pub fn of_view(view: &EntryView) -> EntryFields {
        EntryFields {
            description: view.description.clone(),
            project_id: view.project_id,
            tag_ids: view.tag_ids.clone(),
            billable: view.billable,
        }
    }
}
