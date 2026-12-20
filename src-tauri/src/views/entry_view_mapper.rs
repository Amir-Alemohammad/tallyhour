use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::LocalSpan;
use tallyhour_core::zone::LocalZone;

use super::CatalogLookup;
use crate::constants::TIME_RANGE_SEPARATOR;
use crate::types::EntryView;

/// Turns stored entries into the labelled views the UI shows.
pub struct EntryViewMapper<'a> {
    lookup: &'a CatalogLookup,
    zone: &'a dyn LocalZone,
}

impl<'a> EntryViewMapper<'a> {
    pub fn new(lookup: &'a CatalogLookup, zone: &'a dyn LocalZone) -> EntryViewMapper<'a> {
        EntryViewMapper { lookup, zone }
    }

    pub fn map(&self, entry: &TimeEntry) -> EntryView {
        let (project_name, project_color) = self.lookup.project(entry.project_id);
        let minutes = entry.minutes();
        let (span, to) = match entry.end_utc_ms {
            Some(end) => {
                let span = LocalSpan::of_entry(entry.start_utc_ms, end, self.zone);
                let to = span.to_text();
                (span, Some(to))
            }
            None => (LocalSpan::of_start(entry.start_utc_ms, self.zone), None),
        };
        let (range_label, duration_label) = Self::labels(&span, entry.seconds());
        EntryView {
            id: entry.id.0,
            description: entry.description.clone(),
            project_id: entry.project_id.map(|id| id.0),
            project_name,
            project_color,
            tag_ids: entry.tag_ids.iter().map(|id| id.0).collect(),
            tag_names: self.lookup.tag_names(&entry.tag_ids),
            billable: entry.billable,
            start_utc_ms: entry.start_utc_ms,
            end_utc_ms: entry.end_utc_ms,
            date: span.date_text(),
            from: span.from_text(),
            to,
            minutes,
            range_label,
            duration_label,
        }
    }

    /// Empty labels while the entry is running.
    fn labels(span: &LocalSpan, seconds: Option<i64>) -> (String, String) {
        match seconds {
            Some(seconds) => (
                format!(
                    "{}{TIME_RANGE_SEPARATOR}{}",
                    span.from_text(),
                    span.to_text()
                ),
                DurationFormat::hms_from_seconds(seconds),
            ),
            None => (String::new(), String::new()),
        }
    }
}
