use std::collections::HashSet;

use tallyhour_core::clockify::{ClockifyRows, ImportPlanner};
use tallyhour_core::types::clockify::{DateDetection, DateOrder, RowsRead};
use tallyhour_core::types::import_plan::{ImportCatalog, ImportPlan};
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::import::ImportRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;
use tallyhour_store::types::import_counts::ImportCounts;

use super::ProjectPalette;
use crate::constants::IMPORT_NOTHING_NEW;
use crate::errors::AppError;
use crate::types::{ImportPreview, ImportSnapshot, StagedImport};
use crate::views::ImportMapper;

/// The steps of planning a staged Clockify file against the database, and writing it.
///
/// Reading rows needs no database; the steps that do take the locked `&Database`, so the caller
/// (`ImportStaging`) decides what runs under the lock.
pub struct ImportService<'a> {
    zone: &'a dyn LocalZone,
}

impl<'a> ImportService<'a> {
    pub fn new(zone: &'a dyn LocalZone) -> ImportService<'a> {
        ImportService { zone }
    }

    /// A detected order wins over the chosen one; an ambiguous file has only the chosen one.
    pub fn order(staged: &StagedImport, chosen: Option<DateOrder>) -> Option<DateOrder> {
        match staged.detection {
            DateDetection::Known(order) => Some(order),
            DateDetection::Ambiguous => chosen,
        }
    }

    /// The order question, shown before anything else while the order is unknown.
    pub fn asking(staged: &StagedImport, zone_label: &str) -> ImportPreview {
        ImportMapper::asking(&staged.file_name, Self::sample(staged), zone_label)
    }

    /// The staged table's rows read in `order`.
    pub fn rows(&self, staged: &StagedImport, order: DateOrder) -> RowsRead {
        ClockifyRows::read(&staged.table, order, self.zone)
    }

    /// The entries already in the rows' range, and the catalog with archived projects.
    pub fn snapshot(db: &Database, read: &RowsRead) -> Result<ImportSnapshot, AppError> {
        let keys = match read.utc_range() {
            Some((from, to)) => EntryRepo::new(db).keys_between(from, to)?,
            None => HashSet::new(),
        };
        Ok(ImportSnapshot {
            keys,
            projects: ProjectRepo::new(db).list(true)?,
            tags: TagRepo::new(db).list()?,
        })
    }

    /// What importing `read` against `snapshot` will do.
    pub fn preview(
        staged: &StagedImport,
        order: DateOrder,
        read: RowsRead,
        snapshot: &ImportSnapshot,
        zone_label: &str,
    ) -> ImportPreview {
        ImportMapper::preview(
            &staged.file_name,
            order,
            &Self::plan(read, snapshot),
            zone_label,
        )
    }

    /// Plans `read` against `db` and writes every new entry, project and tag in one
    /// transaction; run under one lock, so the plan written is the plan made.
    pub fn write(db: &Database, read: RowsRead) -> Result<ImportCounts, AppError> {
        let snapshot = Self::snapshot(db, &read)?;
        let plan = Self::plan(read, &snapshot);
        if plan.entries.is_empty() {
            return Err(AppError::InvalidInput(IMPORT_NOTHING_NEW.into()));
        }
        let colors = ProjectPalette::next_n(db, plan.new_projects.len())?;
        Ok(ImportRepo::new(db).apply(&plan, &colors)?)
    }

    /// The first start date written in the file, shown with the order question.
    fn sample(staged: &StagedImport) -> Option<String> {
        staged
            .table
            .records
            .iter()
            .map(|record| &record.start_date)
            .find(|date| !date.is_empty())
            .cloned()
    }

    fn plan(read: RowsRead, snapshot: &ImportSnapshot) -> ImportPlan {
        let catalog = ImportCatalog {
            projects: &snapshot.projects,
            tags: &snapshot.tags,
        };
        ImportPlanner::plan(read, catalog, &snapshot.keys)
    }
}
