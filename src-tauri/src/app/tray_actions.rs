use tallyhour_store::clock::Clock;
use tauri::{AppHandle, Manager, Runtime};

use super::{AppState, LiveZone, WindowPolicy};
use crate::constants::{
    EXIT_CODE_OK, TRAY_ACTION_FAILED, TRAY_ITEM_OPEN, TRAY_ITEM_QUIT, TRAY_ITEM_START,
    TRAY_ITEM_STOP,
};
use crate::errors::AppError;
use crate::platform::TauriUiSignal;
use crate::ports::UiSignal;
use crate::services::TimerService;

/// What the tray menu items do. Like a command, an action reads the clock itself.
pub struct TrayActions;

impl TrayActions {
    pub fn handle<R: Runtime>(app: &AppHandle<R>, id: &str) {
        match id {
            TRAY_ITEM_STOP => Self::change_timer(app, |timer, now| timer.stop(now).map(drop)),
            TRAY_ITEM_START => {
                Self::change_timer(app, |timer, now| timer.start_last(now).map(drop))
            }
            TRAY_ITEM_OPEN => WindowPolicy::show_main(app),
            TRAY_ITEM_QUIT => app.exit(EXIT_CODE_OK),
            _ => {}
        }
    }

    /// Runs `change` through the same `TimerService` path as the timer commands, then tells the
    /// window to reload. The database lock is released before the window is told.
    fn change_timer<R: Runtime>(
        app: &AppHandle<R>,
        change: impl FnOnce(&TimerService, i64) -> Result<(), AppError>,
    ) {
        let now_ms = Clock::now_ms();
        let zone = app.state::<LiveZone>();
        let changed = app
            .state::<AppState>()
            .with_db(|db| change(&TimerService::new(db, &*zone), now_ms));
        match changed {
            Ok(()) => TauriUiSignal::new(app.clone()).timer_changed(),
            Err(error) => eprintln!("{TRAY_ACTION_FAILED}{error}"),
        }
    }
}
