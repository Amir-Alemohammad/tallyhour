use tauri::{AppHandle, Manager, Runtime};

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::ports::SnapshotSource;
use crate::services::TrackingSnapshotService;
use crate::types::TrackingSnapshot;

/// Reads the tracking snapshot from the app's database. The data is cloned out and the
/// database lock is released before `snapshot` returns, so a tick never holds it.
pub struct StateSnapshots<R: Runtime> {
    handle: AppHandle<R>,
}

impl<R: Runtime> StateSnapshots<R> {
    pub fn new(handle: AppHandle<R>) -> StateSnapshots<R> {
        StateSnapshots { handle }
    }
}

impl<R: Runtime> SnapshotSource for StateSnapshots<R> {
    fn snapshot(&self) -> Result<TrackingSnapshot, AppError> {
        let zone = self.handle.state::<LiveZone>();
        self.handle
            .state::<AppState>()
            .with_db(|db| TrackingSnapshotService::new(db, &*zone).snapshot())
    }
}
