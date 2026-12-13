use tauri::{AppHandle, Manager, RunEvent, Runtime, Window, WindowEvent};

use crate::constants::MAIN_WINDOW_LABEL;
use crate::types::TrayPresence;

/// How the main window comes and goes: closing hides it to the tray, and the tray, a second
/// launch, an idle prompt or the macOS Dock bring it back.
pub struct WindowPolicy;

impl WindowPolicy {
    /// Shows, unminimizes and focuses the main window; each step is best effort.
    pub fn show_main<R: Runtime>(handle: &AppHandle<R>) {
        if let Some(window) = handle.get_webview_window(MAIN_WINDOW_LABEL) {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }

    /// Whether a close hides the window: only when a tray was created. No recorded presence
    /// counts as no tray, so the close quits.
    pub fn hides_on_close(presence: Option<TrayPresence>) -> bool {
        presence.is_some_and(TrayPresence::hides_on_close)
    }

    /// Closing the main window hides it, so the timer keeps running in the tray. Without a
    /// tray, the close goes through and quits the app.
    pub fn on_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
        if let WindowEvent::CloseRequested { api, .. } = event {
            let presence = window.try_state::<TrayPresence>().map(|state| *state);
            if Self::hides_on_close(presence) && window.label() == MAIN_WINDOW_LABEL {
                api.prevent_close();
                let _ = window.hide();
            }
        }
    }

    /// On macOS a click on the Dock icon brings the hidden window back.
    pub fn on_run_event<R: Runtime>(handle: &AppHandle<R>, event: RunEvent) {
        #[cfg(target_os = "macos")]
        {
            if let RunEvent::Reopen { .. } = event {
                Self::show_main(handle);
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (handle, event);
    }
}
