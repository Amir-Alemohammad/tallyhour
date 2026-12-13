use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use super::timer_service::TimerService;
use crate::errors::AppError;
use crate::types::TrackingSnapshot;

/// Reads what the tracking loop needs on each tick: the running entry and the tracking settings.
pub struct TrackingSnapshotService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> TrackingSnapshotService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> TrackingSnapshotService<'a> {
        TrackingSnapshotService { db, zone }
    }

    pub fn snapshot(&self) -> Result<TrackingSnapshot, AppError> {
        Ok(TrackingSnapshot {
            running: TimerService::new(self.db, self.zone).running()?,
            tracking: SettingsRepo::new(self.db).load()?.tracking,
        })
    }
}
