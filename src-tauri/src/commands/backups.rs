use std::sync::Arc;

use tallyhour_core::zone::LocalZone;
use tallyhour_store::clock::Clock;
use tauri::{AppHandle, Manager, Runtime, State};

use crate::app::{AppState, LiveZone, PendingFiles};
use crate::constants::BACKUP_FILTER;
use crate::errors::AppError;
use crate::platform::TauriUiSignal;
use crate::services::{
    BackupService, DataEpoch, DataReset, IdleInbox, OpenPicker, RestoreStaging, SavePicker,
};
use crate::types::{ExportSaved, Now, RestoreDone, RestorePreview};

/// Asks where to save, then writes the JSON backup there; `None` when the dialog is cancelled.
/// No database lock is held while the dialog is open.
#[tauri::command(rename_all = "snake_case")]
pub async fn backup_save<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<Option<ExportSaved>, AppError> {
    let file_name = BackupService::file_name(Now::current(&*zone).today);
    let picked = SavePicker::new(app).pick(file_name, BACKUP_FILTER).await?;
    BackupService::new(&state).save_if_picked(picked, Clock::now_ms())
}

/// Asks for a backup, then reads, parses, stages and previews it off the main thread; `None`
/// when the dialog is cancelled. No lock is held while the dialog is open.
#[tauri::command(rename_all = "snake_case")]
pub async fn restore_pick<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Option<RestorePreview>, AppError> {
    let Some(path) = OpenPicker::new(app.clone()).pick(BACKUP_FILTER).await? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let pending = app.state::<PendingFiles>();
        let state = app.state::<AppState>();
        let epoch = app.state::<Arc<DataEpoch>>();
        let zone = app.state::<LiveZone>();
        RestoreStaging::new(&pending, &state, &epoch, &*zone).stage(&path)
    })
    .await
    .map_err(|error| AppError::Internal(error.to_string()))?
    .map(Some)
}

/// Replaces all data with the staged backup, after copying the database beside itself; the
/// staged backup is used up either way. On success the data epoch was bumped under the database
/// lock (the tracking runner forgets its memory on its next tick); then the waiting idle prompt
/// is dropped and the window told to reload. Runs off the main thread.
#[tauri::command(rename_all = "snake_case", async)]
pub fn restore_confirm<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    pending: State<'_, PendingFiles>,
    inbox: State<'_, Arc<IdleInbox>>,
    epoch: State<'_, Arc<DataEpoch>>,
) -> Result<RestoreDone, AppError> {
    let local_now = zone.local(Clock::now_ms());
    let done = RestoreStaging::new(&pending, &state, &epoch, &*zone).confirm(local_now)?;
    DataReset::new(&inbox).after_restore(&TauriUiSignal::new(app));
    Ok(done)
}

/// Drops the staged backup, so a later confirm finds nothing. Runs off the main thread.
#[tauri::command(rename_all = "snake_case", async)]
pub fn restore_cancel(pending: State<'_, PendingFiles>) {
    pending.restore.clear();
}
