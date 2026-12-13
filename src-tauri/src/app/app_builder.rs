use std::path::PathBuf;
use std::sync::Arc;

use tauri::{App, AppHandle, Builder, Manager, Wry};

use super::{AppState, CommandRegistry};
use crate::constants::{DATA_DIR_ENV, MAIN_WINDOW_LABEL};
use crate::errors::AppError;
use crate::paths::AppPaths;
use crate::services::IdleInbox;

/// Assembles the Tauri builder: plugins, commands and the start-up hook that opens the database.
pub struct AppBuilder;

impl AppBuilder {
    pub fn build(builder: Builder<Wry>) -> Builder<Wry> {
        CommandRegistry::attach(builder)
            // First among the plugins, as the plugin requires: a second launch brings this
            // instance's window forward instead of starting another app.
            .plugin(tauri_plugin_single_instance::init(|handle, _args, _cwd| {
                Self::show_main_window(handle)
            }))
            .plugin(tauri_plugin_window_state::Builder::default().build())
            .plugin(tauri_plugin_dialog::init())
            .manage(Arc::new(IdleInbox::default()))
            .setup(|app| {
                let state = Self::open_state(app).inspect_err(|error| {
                    eprintln!("Tallyhour could not open its data: {error}");
                })?;
                app.manage(state);
                Ok(())
            })
    }

    fn open_state(app: &App<Wry>) -> Result<AppState, AppError> {
        let system_data_dir = app
            .path()
            .data_dir()
            .map_err(|error| AppError::Io(error.to_string()))?;
        let override_dir = std::env::var_os(DATA_DIR_ENV).map(PathBuf::from);
        AppState::open(&AppPaths::resolve(&system_data_dir, override_dir))
    }

    /// Shows, unminimizes and focuses the main window; each step is best effort.
    fn show_main_window(handle: &AppHandle<Wry>) {
        if let Some(window) = handle.get_webview_window(MAIN_WINDOW_LABEL) {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }
}
