use tauri::{Manager, Runtime, Window, WindowEvent};
use tauri_plugin_window_state::AppHandleExt;

use crate::constants::{WINDOW_STATE_FLAGS, WINDOW_STATE_SAVE_FAILED};

/// Writes the window's size and position to disk while the app runs, not only at a clean quit:
/// closing the window only hides it to the tray, so a logout or crash afterwards would lose them.
pub struct WindowStateKeeper;

impl WindowStateKeeper {
    /// Saves when the window is closed to the tray or loses focus. Focus loss is frequent (every
    /// Alt+Tab) but cheap: the state file is a few hundred bytes.
    pub fn on_window_event<R: Runtime>(window: &Window<R>, event: &WindowEvent) {
        if Self::saves_on(event) {
            if let Err(error) = window.app_handle().save_window_state(WINDOW_STATE_FLAGS) {
                eprintln!("{WINDOW_STATE_SAVE_FAILED}{error}");
            }
        }
    }

    pub fn saves_on(event: &WindowEvent) -> bool {
        matches!(
            event,
            WindowEvent::CloseRequested { .. } | WindowEvent::Focused(false)
        )
    }
}
