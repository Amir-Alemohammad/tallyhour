use std::collections::HashSet;

use chrono::NaiveDate;

use super::catalog_names::CatalogNames;
use crate::types::clockify::{ImportRow, RowsRead};
use crate::types::ids::{ProjectId, TagId};
use crate::types::import_plan::{ImportCatalog, ImportKey, ImportPlan, PlannedEntry};

/// Decides which rows become entries, which are duplicates, and which projects
/// and tags an import creates.
pub struct ImportPlanner<'a> {
    existing: &'a HashSet<ImportKey>,
    seen: HashSet<ImportKey>,
    projects: CatalogNames<ProjectId>,
    tags: CatalogNames<TagId>,
    entries: Vec<PlannedEntry>,
    duplicates: usize,
    first_date: Option<NaiveDate>,
    last_date: Option<NaiveDate>,
}

impl<'a> ImportPlanner<'a> {
    /// Rows are planned in file order. A row whose key is in `existing`, or was
    /// taken by an earlier row, is counted as a duplicate and adds nothing else.
    pub fn plan(
        read: RowsRead,
        catalog: ImportCatalog<'_>,
        existing: &'a HashSet<ImportKey>,
    ) -> ImportPlan {
        let mut planner = ImportPlanner {
            existing,
            seen: HashSet::new(),
            projects: CatalogNames::new(catalog.projects.iter().map(|p| (p.name.as_str(), p.id))),
            tags: CatalogNames::new(catalog.tags.iter().map(|t| (t.name.as_str(), t.id))),
            entries: Vec::new(),
            duplicates: 0,
            first_date: None,
            last_date: None,
        };
        for row in read.rows {
            planner.add(row);
        }
        ImportPlan {
            entries: planner.entries,
            new_projects: planner.projects.into_new_names(),
            new_tags: planner.tags.into_new_names(),
            duplicates: planner.duplicates,
            skipped: read.skipped,
            row_count: read.row_count,
            clock: read.clock,
            first_date: planner.first_date,
            last_date: planner.last_date,
        }
    }

    fn add(&mut self, row: ImportRow) {
        let key = Self::key(&row);
        if self.existing.contains(&key) || !self.seen.insert(key) {
            self.duplicates += 1;
            return;
        }
        self.widen_dates(row.start_date);
        let entry = PlannedEntry {
            project: row
                .project
                .as_deref()
                .map(|name| self.projects.resolve(name)),
            tags: row
                .tags
                .iter()
                .map(|name| self.tags.resolve(name))
                .collect(),
            description: row.description,
            billable: row.billable,
            start_utc_ms: row.start_utc_ms,
            end_utc_ms: row.end_utc_ms,
        };
        self.entries.push(entry);
    }

    fn key(row: &ImportRow) -> ImportKey {
        ImportKey {
            start_utc_ms: row.start_utc_ms,
            end_utc_ms: row.end_utc_ms,
            description: row.description.clone(),
        }
    }

    fn widen_dates(&mut self, date: NaiveDate) {
        self.first_date = Some(self.first_date.map_or(date, |first| first.min(date)));
        self.last_date = Some(self.last_date.map_or(date, |last| last.max(date)));
    }
}
