use std::path::PathBuf;
use std::sync::Arc;

use tauri::{App, AppHandle, Builder, Manager, Wry};

use super::{
    AppState, CommandRegistry, LiveZone, PendingFiles, RunnerParts, TrackingRunner, WindowPolicy,
    WindowStateKeeper,
};
use crate::constants::{DATA_DIR_ENV, WINDOW_STATE_FLAGS};
use crate::errors::AppError;
use crate::paths::AppPaths;
use crate::platform::{StateSnapshots, SystemIdle, TauriNotifier, TauriTray, TauriUiSignal};
use crate::services::{DataEpoch, IdleInbox};

/// Assembles the Tauri builder: plugins, commands, the window policy and the start-up hook that
/// opens the database and starts tracking.
pub struct AppBuilder;

impl AppBuilder {
    pub fn build(builder: Builder<Wry>) -> Builder<Wry> {
        CommandRegistry::attach(builder)
            // First among the plugins, as the plugin requires: a second launch brings this
            // instance's window forward instead of starting another app.
            .plugin(tauri_plugin_single_instance::init(|handle, _args, _cwd| {
                WindowPolicy::show_main(handle)
            }))
            .plugin(
                tauri_plugin_window_state::Builder::default()
                    .with_state_flags(WINDOW_STATE_FLAGS)
                    .build(),
            )
            .plugin(tauri_plugin_dialog::init())
            .plugin(tauri_plugin_notification::init())
            // Saved first, so a close that hides the window to the tray stores its size.
            .on_window_event(|window, event| {
                WindowStateKeeper::on_window_event(window, event);
                WindowPolicy::on_window_event(window, event);
            })
            .manage(Arc::new(IdleInbox::default()))
            .manage(Arc::new(DataEpoch::default()))
            .manage(PendingFiles::default())
            .setup(|app| {
                let state = Self::open_state(app).inspect_err(|error| {
                    eprintln!("Tallyhour could not open its data: {error}");
                })?;
                let zone = state.with_db(|db| Ok(LiveZone::load(db)))?;
                app.manage(state);
                app.manage(zone);
                Self::start_tracking(app.handle());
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

    /// Creates the tray and starts the tracking runner on its own thread.
    fn start_tracking(handle: &AppHandle<Wry>) {
        let (tray, presence) = TauriTray::view(handle);
        handle.manage(presence);
        let parts = RunnerParts {
            snapshots: Box::new(StateSnapshots::new(handle.clone())),
            idle: SystemIdle::source(),
            notifier: Box::new(TauriNotifier::new(handle.clone())),
            tray,
            ui: Box::new(TauriUiSignal::new(handle.clone())),
            inbox: handle.state::<Arc<IdleInbox>>().inner().clone(),
            epoch: handle.state::<Arc<DataEpoch>>().inner().clone(),
            zone: Box::new(handle.state::<LiveZone>().inner().clone()),
        };
        TrackingRunner::new(parts).spawn();
    }
}
