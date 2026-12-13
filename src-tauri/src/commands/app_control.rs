use tauri::{AppHandle, Runtime};

use crate::constants::EXIT_CODE_OK;

/// Quits the app; closing the window only hides it to the tray. Generic over the runtime so the
/// command list still builds on Tauri's mock runtime.
#[tauri::command(rename_all = "snake_case")]
pub fn quit_app<R: Runtime>(app: AppHandle<R>) {
    app.exit(EXIT_CODE_OK);
}
