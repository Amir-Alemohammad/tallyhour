use std::cmp::Reverse;

use crate::constants::{NO_PROJECT_COLOR, NO_PROJECT_LABEL};
use crate::types::entry::TimeEntry;
use crate::types::project::Project;
use crate::types::report::{ReportFilter, ReportRow};
use crate::types::tag::Tag;
use crate::types::{Period, Rounding};
use crate::zone::LocalZone;

/// Turns stored entries into the rows every report is built from.
pub struct ReportRows<'a> {
    projects: &'a [Project],
    tags: &'a [Tag],
    rounding: Rounding,
    zone: &'a dyn LocalZone,
}

impl<'a> ReportRows<'a> {
    /// Finished entries starting inside `period` that pass `filter`,
    /// newest first.
    pub fn build(
        entries: &[TimeEntry],
        projects: &[Project],
        tags: &[Tag],
        period: &Period,
        filter: &ReportFilter,
        rounding: Rounding,
        zone: &dyn LocalZone,
    ) -> Vec<ReportRow> {
        let builder = ReportRows {
            projects,
            tags,
            rounding,
            zone,
        };
        let mut rows: Vec<ReportRow> = entries
            .iter()
            .filter(|entry| filter.matches(entry))
            .filter_map(|entry| builder.row(entry))
            .filter(|row| period.contains(row.date))
            .collect();
        rows.sort_by_key(|row| Reverse((row.date, row.start, row.entry_id)));
        rows
    }

    /// `None` for a running entry.
    fn row(&self, entry: &TimeEntry) -> Option<ReportRow> {
        let minutes = entry.minutes()?;
        let end_ms = entry.end_utc_ms?;
        let start = self.zone.local(entry.start_utc_ms);
        let end = self.zone.local(end_ms);
        let project = self.project_of(entry);
        Some(ReportRow {
            entry_id: entry.id,
            description: entry.description.clone(),
            project_id: entry.project_id,
            project_name: project
                .map_or(NO_PROJECT_LABEL, |p| p.name.as_str())
                .to_string(),
            project_color: project
                .map_or(NO_PROJECT_COLOR, |p| p.color.as_str())
                .to_string(),
            tag_names: self.tag_names(entry),
            billable: entry.billable,
            date: start.date(),
            start: start.time(),
            end: end.time(),
            end_date: end.date(),
            minutes: self.rounding.apply(minutes),
        })
    }

    fn project_of(&self, entry: &TimeEntry) -> Option<&Project> {
        let id = entry.project_id?;
        self.projects.iter().find(|project| project.id == id)
    }

    fn tag_names(&self, entry: &TimeEntry) -> Vec<String> {
        entry
            .tag_ids
            .iter()
            .filter_map(|id| self.tags.iter().find(|tag| tag.id == *id))
            .map(|tag| tag.name.clone())
            .collect()
    }
}
