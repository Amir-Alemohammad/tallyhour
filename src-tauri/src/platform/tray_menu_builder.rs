use tauri::menu::{MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Runtime};

use crate::constants::{
    TRAY_HEADER_PLACEHOLDER, TRAY_ITEM_DESCRIPTION, TRAY_ITEM_DETAIL, TRAY_ITEM_OPEN,
    TRAY_ITEM_QUIT, TRAY_ITEM_START, TRAY_ITEM_STOP, TRAY_TEXT_OPEN, TRAY_TEXT_QUIT,
    TRAY_TEXT_START, TRAY_TEXT_STOP,
};
use crate::types::TrayMenuItems;

/// The one-time factory of the tray menu's items.
pub struct TrayMenuBuilder;

impl TrayMenuBuilder {
    pub fn items<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<TrayMenuItems<R>> {
        Ok(TrayMenuItems {
            start: Self::action(app, TRAY_ITEM_START, TRAY_TEXT_START)?,
            stop: Self::action(app, TRAY_ITEM_STOP, TRAY_TEXT_STOP)?,
            open: Self::action(app, TRAY_ITEM_OPEN, TRAY_TEXT_OPEN)?,
            quit: Self::action(app, TRAY_ITEM_QUIT, TRAY_TEXT_QUIT)?,
            description: Self::header_line(app, TRAY_ITEM_DESCRIPTION)?,
            detail: Self::header_line(app, TRAY_ITEM_DETAIL)?,
            first_separator: PredefinedMenuItem::separator(app)?,
            second_separator: PredefinedMenuItem::separator(app)?,
        })
    }

    fn action<R: Runtime>(app: &AppHandle<R>, id: &str, text: &str) -> tauri::Result<MenuItem<R>> {
        MenuItem::with_id(app, id, text, true, None::<&str>)
    }

    fn header_line<R: Runtime>(app: &AppHandle<R>, id: &str) -> tauri::Result<MenuItem<R>> {
        MenuItem::with_id(app, id, TRAY_HEADER_PLACEHOLDER, false, None::<&str>)
    }
}
