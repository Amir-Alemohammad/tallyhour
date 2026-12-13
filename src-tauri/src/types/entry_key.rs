use tallyhour_core::types::entry::TimeEntry;

use super::EntryView;

/// One entry, told apart by its id and its start: ids are reused after a discard, so the id
/// alone could name a later entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EntryKey {
    pub id: i64,
    pub start_ms: i64,
}

impl EntryKey {
    pub fn of_view(entry: &EntryView) -> EntryKey {
        EntryKey {
            id: entry.id,
            start_ms: entry.start_utc_ms,
        }
    }

    pub fn of_entry(entry: &TimeEntry) -> EntryKey {
        EntryKey {
            id: entry.id.0,
            start_ms: entry.start_utc_ms,
        }
    }
}
