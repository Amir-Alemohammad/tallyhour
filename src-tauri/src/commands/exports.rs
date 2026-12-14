use tauri::{AppHandle, Runtime, State};

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::{ExportService, SavePicker};
use crate::types::{ExportPreview, ExportRequest, ExportSaved};

#[tauri::command(rename_all = "snake_case")]
pub fn export_preview(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    request: ExportRequest,
) -> Result<ExportPreview, AppError> {
    state.with_db(|db| ExportService::new(db, &*zone, &zone.name()).preview(&request))
}

/// Asks where to save, then writes the export there; `None` when the dialog is cancelled.
/// The database lock is held only while the report loads, never during the dialog, the
/// rendering or the file write.
#[tauri::command(rename_all = "snake_case")]
pub async fn export_file<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    request: ExportRequest,
) -> Result<Option<ExportSaved>, AppError> {
    let file_name = ExportService::file_name(&request)?;
    let picked = SavePicker::new(app)
        .pick(file_name, request.format.into())
        .await?;
    ExportService::save_if_picked(&request, picked, || {
        state.with_db(|db| ExportService::new(db, &*zone, &zone.name()).load(&request))
    })
}
