use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::backup::check::BackupCheck;
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::backup::safety_copy::SafetyCopy;
use tallyhour_store::database::Database;
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::entries::EntryRepo;

use super::{PathName, SafetyCopyName};
use crate::constants::RESTORE_COPY_TAKEN;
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

    /// Parses and checks the picked file; a file that is not a backup, is too new, or is
    /// damaged is refused here, before any preview or safety copy. `confirm` checks again.
    pub fn read(file: PickedFile) -> Result<StagedBackup, AppError> {
        let doc = BackupJson::parse(&file.bytes)?;
        BackupCheck::new(&doc).run()?;
        Ok(StagedBackup {
            doc,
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
        let copy = self.safety_copy(db_path, local_now)?;
        Restorer::new(self.db).replace_all(&staged.doc)?;
        Ok(RestoreMapper::done(&PathName::of(&copy)))
    }

    /// Writes the copy under the first name not taken yet; an existing file is never touched.
    fn safety_copy(&self, db_path: &Path, local_now: NaiveDateTime) -> Result<PathBuf, AppError> {
        for copy in SafetyCopyName::candidates(db_path, local_now) {
            match SafetyCopy::write(self.db, &copy) {
                Ok(()) => return Ok(copy),
                Err(StoreError::Io(error)) if error.kind() == ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error.into()),
            }
        }
        Err(AppError::InvalidInput(RESTORE_COPY_TAKEN.into()))
    }
}
