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

use super::ProjectPalette;
use crate::app::AppState;
use crate::constants::{IMPORT_NOTHING_NEW, IMPORT_PICK_ORDER_FIRST};
use crate::errors::AppError;
use crate::types::{ImportDone, ImportPreview, ImportSnapshot, StagedImport};
use crate::views::ImportMapper;

/// Plans a staged Clockify file against the database, and writes it.
///
/// Rows are read from the staged table outside the database lock; the lock covers only the
/// reads the plan needs and, on commit, the planning and the write, so the plan written is the
/// plan made against that same state.
pub struct ImportService<'a> {
    state: &'a AppState,
    zone: &'a dyn LocalZone,
}

impl<'a> ImportService<'a> {
    pub fn new(state: &'a AppState, zone: &'a dyn LocalZone) -> ImportService<'a> {
        ImportService { state, zone }
    }

    /// What the import will do; while the date order is unknown, the question instead.
    pub fn preview(
        &self,
        staged: &StagedImport,
        chosen: Option<DateOrder>,
    ) -> Result<ImportPreview, AppError> {
        let Some(order) = Self::order(staged, chosen) else {
            return Ok(ImportMapper::asking(
                &staged.file_name,
                Self::sample(staged),
            ));
        };
        let read = ClockifyRows::read(&staged.table, order, self.zone);
        let snapshot = self.state.with_db(|db| Self::snapshot(db, &read))?;
        let plan = Self::plan(read, &snapshot);
        Ok(ImportMapper::preview(&staged.file_name, order, &plan))
    }

    /// Writes every new entry, project and tag in one transaction. Never guesses an order.
    pub fn commit(
        &self,
        staged: &StagedImport,
        chosen: Option<DateOrder>,
    ) -> Result<ImportDone, AppError> {
        let order = Self::order(staged, chosen)
            .ok_or_else(|| AppError::InvalidInput(IMPORT_PICK_ORDER_FIRST.into()))?;
        let read = ClockifyRows::read(&staged.table, order, self.zone);
        let counts = self.state.with_db(|db| {
            let snapshot = Self::snapshot(db, &read)?;
            let plan = Self::plan(read, &snapshot);
            if plan.entries.is_empty() {
                return Err(AppError::InvalidInput(IMPORT_NOTHING_NEW.into()));
            }
            let colors = ProjectPalette::next_n(db, plan.new_projects.len())?;
            Ok(ImportRepo::new(db).apply(&plan, &colors)?)
        })?;
        Ok(ImportMapper::done(&counts))
    }

    /// A detected order wins over the chosen one; an ambiguous file has only the chosen one.
    fn order(staged: &StagedImport, chosen: Option<DateOrder>) -> Option<DateOrder> {
        match staged.detection {
            DateDetection::Known(order) => Some(order),
            DateDetection::Ambiguous => chosen,
        }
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

    /// The entries already in the rows' range, and the catalog with archived projects.
    fn snapshot(db: &Database, read: &RowsRead) -> Result<ImportSnapshot, AppError> {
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

    fn plan(read: RowsRead, snapshot: &ImportSnapshot) -> ImportPlan {
        let catalog = ImportCatalog {
            projects: &snapshot.projects,
            tags: &snapshot.tags,
        };
        ImportPlanner::plan(read, catalog, &snapshot.keys)
    }
}
