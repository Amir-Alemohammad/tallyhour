use std::collections::HashMap;

use tallyhour_core::duration::DurationFormat;
use tallyhour_core::labels::DateLabels;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::EntryId;
use tallyhour_core::types::report::ReportRow;

use super::{DisplayText, EntryViewMapper};
use crate::constants::{NO_DESCRIPTION, TAG_SEPARATOR};
use crate::types::{DetailPage, DetailRowView};

/// Formats the Detailed tab: one page of report rows, newest first.
pub struct DetailMapper;

impl DetailMapper {
    pub fn page(
        rows: &[ReportRow],
        entries: &HashMap<EntryId, &TimeEntry>,
        mapper: &EntryViewMapper,
        limit: usize,
    ) -> DetailPage {
        DetailPage {
            rows: rows
                .iter()
                .take(limit)
                .filter_map(|row| {
                    entries
                        .get(&row.entry_id)
                        .map(|e| Self::row(row, e, mapper))
                })
                .collect(),
            total_count: rows.len() as u32,
            count_label: DisplayText::entries(rows.len()),
            has_more: rows.len() > limit,
        }
    }

    /// Description and tags come from the entry view, so they read as in the edit dialog.
    fn row(row: &ReportRow, entry: &TimeEntry, mapper: &EntryViewMapper) -> DetailRowView {
        let view = mapper.map(entry);
        let muted = view.description.is_empty();
        DetailRowView {
            date: DateLabels::day(row.date),
            description: if muted {
                NO_DESCRIPTION.to_string()
            } else {
                view.description.clone()
            },
            description_muted: muted,
            tags: view.tag_names.join(TAG_SEPARATOR),
            duration: DurationFormat::hm(row.minutes),
            entry: view,
        }
    }
}
