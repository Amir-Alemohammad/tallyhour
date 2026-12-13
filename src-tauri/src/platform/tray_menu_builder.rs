use tauri::menu::{IsMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::{AppHandle, Runtime};

use super::MenuLabel;
use crate::constants::{
    TRAY_ITEM_DESCRIPTION, TRAY_ITEM_DETAIL, TRAY_ITEM_OPEN, TRAY_ITEM_QUIT, TRAY_ITEM_START,
    TRAY_ITEM_STOP, TRAY_TEXT_OPEN, TRAY_TEXT_QUIT, TRAY_TEXT_START, TRAY_TEXT_STOP,
};
use crate::types::{TrayHeaderItems, TrayMenu, TrayMenuParts};

/// Builds the tray menu for one shape: the idle menu, or the tracking menu with its header.
pub struct TrayMenuBuilder;

impl TrayMenuBuilder {
    pub fn build<R: Runtime>(
        app: &AppHandle<R>,
        menu: &TrayMenu,
    ) -> tauri::Result<TrayMenuParts<R>> {
        match menu {
            TrayMenu::Idle => Self::idle(app),
            TrayMenu::Tracking {
                description,
                detail,
            } => Self::tracking(app, description, detail),
        }
    }

    /// `▶  Start timer`; separator; `Open Tallyhour`; `Quit`.
    fn idle<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<TrayMenuParts<R>> {
        let start = Self::action(app, TRAY_ITEM_START, TRAY_TEXT_START)?;
        let separator = PredefinedMenuItem::separator(app)?;
        let open = Self::action(app, TRAY_ITEM_OPEN, TRAY_TEXT_OPEN)?;
        let quit = Self::action(app, TRAY_ITEM_QUIT, TRAY_TEXT_QUIT)?;
        let items: [&dyn IsMenuItem<R>; 4] = [&start, &separator, &open, &quit];
        Ok(TrayMenuParts {
            menu: Menu::with_items(app, &items)?,
            header: None,
        })
    }

    /// Description and detail (disabled); separator; `■  Stop timer`; separator;
    /// `Open Tallyhour`; `Quit`.
    fn tracking<R: Runtime>(
        app: &AppHandle<R>,
        description: &str,
        detail: &str,
    ) -> tauri::Result<TrayMenuParts<R>> {
        let header = TrayHeaderItems {
            description: Self::header_line(app, TRAY_ITEM_DESCRIPTION, description)?,
            detail: Self::header_line(app, TRAY_ITEM_DETAIL, detail)?,
        };
        let first = PredefinedMenuItem::separator(app)?;
        let stop = Self::action(app, TRAY_ITEM_STOP, TRAY_TEXT_STOP)?;
        let second = PredefinedMenuItem::separator(app)?;
        let open = Self::action(app, TRAY_ITEM_OPEN, TRAY_TEXT_OPEN)?;
        let quit = Self::action(app, TRAY_ITEM_QUIT, TRAY_TEXT_QUIT)?;
        let items: [&dyn IsMenuItem<R>; 7] = [
            &header.description,
            &header.detail,
            &first,
            &stop,
            &second,
            &open,
            &quit,
        ];
        Ok(TrayMenuParts {
            menu: Menu::with_items(app, &items)?,
            header: Some(header),
        })
    }

    fn action<R: Runtime>(app: &AppHandle<R>, id: &str, text: &str) -> tauri::Result<MenuItem<R>> {
        MenuItem::with_id(app, id, text, true, None::<&str>)
    }

    fn header_line<R: Runtime>(
        app: &AppHandle<R>,
        id: &str,
        text: &str,
    ) -> tauri::Result<MenuItem<R>> {
        MenuItem::with_id(app, id, MenuLabel::literal(text), false, None::<&str>)
    }
}
