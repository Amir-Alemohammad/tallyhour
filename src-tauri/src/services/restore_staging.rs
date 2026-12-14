use std::path::Path;

use chrono::NaiveDateTime;
use tallyhour_core::zone::AppZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use super::{DataEpoch, PickedFileReader, RestoreService};
use crate::app::{AppState, LiveZone, PendingFiles};
use crate::constants::{RESTORE_MAX_BYTES, RESTORE_ZONE_KEPT};
use crate::errors::AppError;
use crate::types::{RestoreDone, RestorePreview, StagedBackup};

/// The restore commands after the dialog: stage a picked backup and preview it, then confirm.
/// Parsing runs outside the database lock.
pub struct RestoreStaging<'a> {
    pending: &'a PendingFiles,
    state: &'a AppState,
    epoch: &'a DataEpoch,
    zone: &'a LiveZone,
}

impl<'a> RestoreStaging<'a> {
    pub fn new(
        pending: &'a PendingFiles,
        state: &'a AppState,
        epoch: &'a DataEpoch,
        zone: &'a LiveZone,
    ) -> RestoreStaging<'a> {
        RestoreStaging {
            pending,
            state,
            epoch,
            zone,
        }
    }

    /// Reads (capped) and parses the backup at `path` and previews it, then stages it. Any
    /// failure leaves nothing staged, not even an earlier pick.
    pub fn stage(&self, path: &Path) -> Result<RestorePreview, AppError> {
        let staged = PickedFileReader::read(path, RESTORE_MAX_BYTES)
            .and_then(RestoreService::read)
            .and_then(|staged| Ok((self.preview(&staged)?, staged)));
        match staged {
            Ok((preview, staged)) => {
                self.pending.restore.put(staged);
                Ok(preview)
            }
            Err(error) => {
                self.pending.restore.clear();
                Err(error)
            }
        }
    }

    /// Restores the staged backup, which is used up whether or not it succeeds: a failed
    /// restore is never retried with the same file. A successful one bumps the data epoch
    /// before the database lock is released, so the tracking runner never reads the restored
    /// data without also seeing the new epoch. After a successful restore the live zone is
    /// reloaded from the restored settings, read under the same lock and applied once it is
    /// released (an unknown saved name becomes the system zone). A settings read that fails
    /// is logged and leaves the zone as it was; the restore itself still succeeded.
    pub fn confirm(&self, local_now: NaiveDateTime) -> Result<RestoreDone, AppError> {
        let taken = self.pending.restore.take()?;
        let (done, setting) = self.state.with_db(|db| {
            let done = RestoreService::new(db, self.zone).confirm(
                &taken.value,
                self.state.db_path(),
                local_now,
            )?;
            self.epoch.bump();
            Ok((done, Self::restored_zone(db)))
        })?;
        if let Some(setting) = setting {
            self.zone.set(AppZone::from_setting(setting.as_deref()));
        }
        Ok(done)
    }

    /// The restored work zone setting; `None` when the settings cannot be read.
    fn restored_zone(db: &Database) -> Option<Option<String>> {
        SettingsRepo::new(db)
            .load()
            .inspect_err(|error| eprintln!("{RESTORE_ZONE_KEPT}{error}"))
            .ok()
            .map(|settings| settings.time_zone)
    }

    fn preview(&self, staged: &StagedBackup) -> Result<RestorePreview, AppError> {
        self.state
            .with_db(|db| RestoreService::new(db, self.zone).preview(staged))
    }
}
