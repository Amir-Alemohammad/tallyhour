use std::path::Path;

use tallyhour_core::types::clockify::DateOrder;
use tallyhour_core::zone::LocalZone;

use super::{ImportReader, ImportService, PickedFileReader};
use crate::app::{AppState, PendingFiles};
use crate::constants::IMPORT_MAX_BYTES;
use crate::errors::AppError;
use crate::types::{ImportDone, ImportPreview};

/// The import commands after the dialog: stage a picked file, preview it, commit it.
pub struct ImportStaging<'a> {
    pending: &'a PendingFiles,
    state: &'a AppState,
    zone: &'a dyn LocalZone,
}

impl<'a> ImportStaging<'a> {
    pub fn new(
        pending: &'a PendingFiles,
        state: &'a AppState,
        zone: &'a dyn LocalZone,
    ) -> ImportStaging<'a> {
        ImportStaging {
            pending,
            state,
            zone,
        }
    }

    /// Reads (capped) and parses the file at `path`, stages it and previews it. Any failure
    /// leaves nothing staged, not even an earlier pick.
    pub fn stage(&self, path: &Path) -> Result<ImportPreview, AppError> {
        let preview = PickedFileReader::read(path, IMPORT_MAX_BYTES)
            .and_then(ImportReader::read)
            .and_then(|staged| {
                self.pending.import.put(staged);
                self.pending
                    .import
                    .with(|staged| self.service().preview(staged, None))
            });
        if preview.is_err() {
            self.pending.import.clear();
        }
        preview
    }

    /// The staged file read in `order` (ignored when the file settles its own order).
    pub fn preview(&self, order: DateOrder) -> Result<ImportPreview, AppError> {
        self.pending
            .import
            .with(|staged| self.service().preview(staged, Some(order)))
    }

    /// Imports the staged file, which is used up on success. On failure it is staged again,
    /// unless a newer pick took its place.
    pub fn commit(&self, order: Option<DateOrder>) -> Result<ImportDone, AppError> {
        let staged = self.pending.import.take()?;
        let done = self.service().commit(&staged, order);
        if done.is_err() {
            self.pending.import.put_back(staged);
        }
        done
    }

    fn service(&self) -> ImportService<'a> {
        ImportService::new(self.state, self.zone)
    }
}
