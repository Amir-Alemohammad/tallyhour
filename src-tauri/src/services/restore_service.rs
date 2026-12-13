use std::path::Path;

use chrono::NaiveDateTime;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::backup::safety_copy::SafetyCopy;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::{PathName, SafetyCopyName};
use crate::errors::AppError;
use crate::types::{PickedFile, RestoreDone, RestorePreview, StagedBackup};
use crate::views::RestoreMapper;

/// Reads a picked backup, previews it, and replaces all data with it, safety copy first.
pub struct RestoreService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> RestoreService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> RestoreService<'a> {
        RestoreService { db, zone }
    }

    /// Parses the picked file; a file that is not a backup, or is too new, is refused.
    pub fn read(file: PickedFile) -> Result<StagedBackup, AppError> {
        Ok(StagedBackup {
            doc: BackupJson::parse(&file.bytes)?,
            file_name: file.name,
        })
    }

    /// What the backup holds, and how many entries restoring it replaces.
    pub fn preview(&self, staged: &StagedBackup) -> Result<RestorePreview, AppError> {
        let current = EntryRepo::new(self.db).count()?;
        Ok(RestoreMapper::preview(staged, current, self.zone))
    }

    /// Copies the database beside `db_path` first; when that fails, nothing is replaced. Then
    /// replaces every row with the backup's in one transaction, or changes nothing.
    pub fn confirm(
        &self,
        staged: &StagedBackup,
        db_path: &Path,
        local_now: NaiveDateTime,
    ) -> Result<RestoreDone, AppError> {
        let copy = SafetyCopyName::beside(db_path, local_now);
        SafetyCopy::write(self.db, &copy)?;
        Restorer::new(self.db).replace_all(&staged.doc)?;
        Ok(RestoreMapper::done(&PathName::of(&copy)))
    }
}
