use std::path::Path;

use tallyhour_core::types::clockify::DateOrder;
use tallyhour_store::clock::Clock;

use super::{ImportReader, ImportService, PickedFileReader};
use crate::app::{AppState, LiveZone, PendingFiles};
use crate::constants::{IMPORT_MAX_BYTES, IMPORT_PICK_ORDER_FIRST};
use crate::errors::AppError;
use crate::types::{ImportDone, ImportPreview, StagedImport};
use crate::views::ImportMapper;

/// The import commands after the dialog: stage a picked file, preview it, commit it. Owns the
/// database lock scope: rows are read outside it; the lock covers only the reads a preview
/// needs and, on commit, the planning and the write together.
pub struct ImportStaging<'a> {
    pending: &'a PendingFiles,
    state: &'a AppState,
    zone: &'a LiveZone,
    service: ImportService<'a>,
}

impl<'a> ImportStaging<'a> {
    pub fn new(
        pending: &'a PendingFiles,
        state: &'a AppState,
        zone: &'a LiveZone,
    ) -> ImportStaging<'a> {
        ImportStaging {
            pending,
            state,
            zone,
            service: ImportService::new(zone),
        }
    }

    /// Reads (capped) and parses the file at `path` and previews it, then stages it. Any
    /// failure leaves nothing staged, not even an earlier pick.
    pub fn stage(&self, path: &Path) -> Result<ImportPreview, AppError> {
        let staged = PickedFileReader::read(path, IMPORT_MAX_BYTES)
            .and_then(ImportReader::read)
            .and_then(|staged| Ok((self.preview_staged(&staged, None)?, staged)));
        match staged {
            Ok((preview, staged)) => {
                self.pending.import.put(staged);
                Ok(preview)
            }
            Err(error) => {
                self.pending.import.clear();
                Err(error)
            }
        }
    }

    /// The staged file read in `order` (ignored when the file settles its own order).
    pub fn preview(&self, order: DateOrder) -> Result<ImportPreview, AppError> {
        self.pending
            .import
            .with(|staged| self.preview_staged(staged, Some(order)))
    }

    /// Imports the staged file, which is used up on success. On failure it is staged again,
    /// unless a pick or a cancel came meanwhile.
    pub fn commit(&self, order: Option<DateOrder>) -> Result<ImportDone, AppError> {
        let taken = self.pending.import.take()?;
        let done = self.commit_staged(&taken.value, order);
        if done.is_err() {
            self.pending.import.put_back(taken);
        }
        done
    }

    /// What importing `staged` will do; while the date order is unknown, the question instead.
    pub fn preview_staged(
        &self,
        staged: &StagedImport,
        chosen: Option<DateOrder>,
    ) -> Result<ImportPreview, AppError> {
        let zone_label = self.zone.label_at(Clock::now_ms());
        let Some(order) = ImportService::order(staged, chosen) else {
            return Ok(ImportService::asking(staged, &zone_label));
        };
        let read = self.service.rows(staged, order);
        let snapshot = self
            .state
            .with_db(|db| ImportService::snapshot(db, &read))?;
        Ok(ImportService::preview(
            staged,
            order,
            read,
            &snapshot,
            &zone_label,
        ))
    }

    /// Writes `staged` in one transaction. Never guesses an order.
    pub fn commit_staged(
        &self,
        staged: &StagedImport,
        chosen: Option<DateOrder>,
    ) -> Result<ImportDone, AppError> {
        let order = ImportService::order(staged, chosen)
            .ok_or_else(|| AppError::InvalidInput(IMPORT_PICK_ORDER_FIRST.into()))?;
        let read = self.service.rows(staged, order);
        let counts = self.state.with_db(|db| ImportService::write(db, read))?;
        Ok(ImportMapper::done(&counts))
    }
}
