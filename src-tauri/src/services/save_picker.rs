use std::path::PathBuf;

use tallyhour_export::types::ExportFormat;
use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::DialogExt;

use crate::errors::AppError;

/// Asks the user where to save an export. The dialog opens from Rust, never from the webview,
/// so the only path ever written is one the user picked.
pub struct SavePicker<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> SavePicker<R> {
    pub fn new(app: AppHandle<R>) -> SavePicker<R> {
        SavePicker { app }
    }

    /// The picked path, or `None` when the dialog is cancelled.
    pub async fn pick(
        &self,
        file_name: String,
        format: ExportFormat,
    ) -> Result<Option<PathBuf>, AppError> {
        let app = self.app.clone();
        let picked = tauri::async_runtime::spawn_blocking(move || {
            app.dialog()
                .file()
                .set_file_name(file_name)
                .add_filter(format.label(), &[format.extension()])
                .blocking_save_file()
        })
        .await
        .map_err(|error| AppError::Io(error.to_string()))?;
        picked
            .map(|path| {
                path.into_path()
                    .map_err(|error| AppError::Io(error.to_string()))
            })
            .transpose()
    }
}
