use std::path::PathBuf;

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::DialogExt;

use crate::errors::AppError;
use crate::types::FileFilter;

/// Asks the user which file to open. The dialog opens from Rust, never from the webview,
/// so the only path ever read is one the user picked.
pub struct OpenPicker<R: Runtime> {
    app: AppHandle<R>,
}

impl<R: Runtime> OpenPicker<R> {
    pub fn new(app: AppHandle<R>) -> OpenPicker<R> {
        OpenPicker { app }
    }

    /// The picked path, or `None` when the dialog is cancelled.
    pub async fn pick(&self, filter: FileFilter) -> Result<Option<PathBuf>, AppError> {
        let app = self.app.clone();
        let picked = tauri::async_runtime::spawn_blocking(move || {
            app.dialog()
                .file()
                .add_filter(filter.label, &[filter.extension])
                .blocking_pick_file()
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
