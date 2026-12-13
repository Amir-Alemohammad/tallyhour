use std::path::PathBuf;

use chrono::NaiveDate;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::reader::BackupReader;

use super::SaveTarget;
use crate::app::AppState;
use crate::constants::{BACKUP_FILE_DATE, BACKUP_FILE_PREFIX, BACKUP_FILTER};
use crate::errors::AppError;
use crate::types::ExportSaved;

/// Writes the whole database as a JSON backup where the user chose. Only the snapshot runs
/// under the database lock; serializing and writing the file come after it is released.
pub struct BackupService<'a> {
    state: &'a AppState,
}

impl<'a> BackupService<'a> {
    pub fn new(state: &'a AppState) -> BackupService<'a> {
        BackupService { state }
    }

    /// The name the save dialog suggests: `tallyhour-backup-2026-12-13.json`.
    pub fn file_name(today: NaiveDate) -> String {
        format!(
            "{BACKUP_FILE_PREFIX}{}.{}",
            today.format(BACKUP_FILE_DATE),
            BACKUP_FILTER.extension
        )
    }

    /// Writes the backup to `picked` (with `.json` added when missing); `None` when the dialog
    /// was cancelled. An older file there is replaced only once the new one is complete.
    pub fn save_if_picked(
        &self,
        picked: Option<PathBuf>,
        now_ms: i64,
    ) -> Result<Option<ExportSaved>, AppError> {
        let Some(picked) = picked else {
            return Ok(None);
        };
        let target = SaveTarget::resolve(picked, BACKUP_FILTER.extension)?;
        let doc = self
            .state
            .with_db(|db| Ok(BackupReader::new(db).snapshot(now_ms)?))?;
        let bytes = BackupJson::to_bytes(&doc)?;
        SaveTarget::write(&target, &bytes).map(Some)
    }
}
