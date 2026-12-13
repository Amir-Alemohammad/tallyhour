use std::sync::Arc;

use tallyhour_core::zone::{LocalZone, SystemZone};
use tallyhour_store::clock::Clock;
use tauri::{AppHandle, Manager, Runtime, State};

use crate::app::{AppState, PendingFiles};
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
) -> Result<Option<ExportSaved>, AppError> {
    let file_name = BackupService::file_name(Now::system().today);
    let picked = SavePicker::new(app).pick(file_name, BACKUP_FILTER).await?;
    state.with_db(|db| BackupService::new(db).save_if_picked(picked, Clock::now_ms()))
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
        RestoreStaging::new(&pending, &state, &SystemZone).stage(&path)
    })
    .await
    .map_err(|error| AppError::Internal(error.to_string()))?
    .map(Some)
}

/// Replaces all data with the staged backup, after copying the database beside itself; the
/// staged backup is used up either way. On success, drops every in-memory state about the old
/// data. Runs off the main thread.
#[tauri::command(rename_all = "snake_case", async)]
pub fn restore_confirm<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    pending: State<'_, PendingFiles>,
    inbox: State<'_, Arc<IdleInbox>>,
    epoch: State<'_, Arc<DataEpoch>>,
) -> Result<RestoreDone, AppError> {
    let local_now = SystemZone.local(Clock::now_ms());
    let done = RestoreStaging::new(&pending, &state, &SystemZone).confirm(local_now)?;
    DataReset::new(&inbox, &epoch).after_restore(&TauriUiSignal::new(app));
    Ok(done)
}

/// Drops the staged backup. Runs off the main thread, as it may wait for a running preview.
#[tauri::command(rename_all = "snake_case", async)]
pub fn restore_cancel(pending: State<'_, PendingFiles>) {
    pending.restore.clear();
}
