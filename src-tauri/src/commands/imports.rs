use tallyhour_core::types::clockify::DateOrder;
use tauri::{AppHandle, Manager, Runtime, State};

use crate::app::{AppState, LiveZone, PendingFiles};
use crate::constants::CLOCKIFY_FILTER;
use crate::errors::AppError;
use crate::services::{ImportStaging, OpenPicker};
use crate::types::{ImportDone, ImportPreview};

/// Asks for a Clockify CSV, then reads, parses, stages and previews it off the main thread;
/// `None` when the dialog is cancelled. No lock is held while the dialog is open.
#[tauri::command(rename_all = "snake_case")]
pub async fn import_clockify_pick<R: Runtime>(
    app: AppHandle<R>,
) -> Result<Option<ImportPreview>, AppError> {
    let Some(path) = OpenPicker::new(app.clone()).pick(CLOCKIFY_FILTER).await? else {
        return Ok(None);
    };
    tauri::async_runtime::spawn_blocking(move || {
        let pending = app.state::<PendingFiles>();
        let state = app.state::<AppState>();
        let zone = app.state::<LiveZone>();
        ImportStaging::new(&pending, &state, &*zone).stage(&path)
    })
    .await
    .map_err(|error| AppError::Internal(error.to_string()))?
    .map(Some)
}

/// The staged file read in the chosen date order. Runs off the main thread.
#[tauri::command(rename_all = "snake_case", async)]
pub fn import_clockify_preview(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    pending: State<'_, PendingFiles>,
    date_order: DateOrder,
) -> Result<ImportPreview, AppError> {
    ImportStaging::new(&pending, &state, &*zone).preview(date_order)
}

/// Imports the staged file; it stays staged if the import fails. Runs off the main thread.
#[tauri::command(rename_all = "snake_case", async)]
pub fn import_clockify_commit(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    pending: State<'_, PendingFiles>,
    date_order: Option<DateOrder>,
) -> Result<ImportDone, AppError> {
    ImportStaging::new(&pending, &state, &*zone).commit(date_order)
}

/// Drops the staged file. Runs off the main thread, as it may wait for a running preview.
#[tauri::command(rename_all = "snake_case", async)]
pub fn import_clockify_cancel(pending: State<'_, PendingFiles>) {
    pending.import.clear();
}
