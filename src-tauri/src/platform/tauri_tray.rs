use std::sync::Mutex;

use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Runtime};

use super::{MenuLabel, TrayGlyph, TrayMenuBuilder};
use crate::app::TrayActions;
use crate::constants::{
    TRAY_CREATE_FAILED, TRAY_GLYPH_SIZE, TRAY_ID, TRAY_TOOLTIP, TRAY_UPDATE_FAILED,
};
use crate::ports::TrayView;
use crate::types::{TrayChange, TrayHeaderItems, TrayMenu, TrayPresence};

/// The tray icon and its menu.
///
/// The tooltip is kept for macOS and StatusNotifier hosts that show it, but it does nothing on
/// Linux AppIndicator (Tauri without `linux-ksni`); there the title carries the elapsed time.
pub struct TauriTray<R: Runtime> {
    app: AppHandle<R>,
    tray: TrayIcon<R>,
    /// The tracking menu's header items, so each second only changes their text.
    header: Mutex<Option<TrayHeaderItems<R>>>,
}

impl<R: Runtime> TauriTray<R> {
    /// Creates the tray with the idle menu; menu clicks go to `TrayActions`.
    pub fn create(app: &AppHandle<R>) -> tauri::Result<TauriTray<R>> {
        let parts = TrayMenuBuilder::build(app, &TrayMenu::Idle)?;
        let tray = TrayIconBuilder::with_id(TRAY_ID)
            .icon_templated(Self::glyph())
            .show_menu_on_left_click(true)
            .tooltip(TRAY_TOOLTIP)
            .menu(&parts.menu)
            .on_menu_event(|app, event| TrayActions::handle(app, event.id().as_ref()))
            .build(app)?;
        Ok(TauriTray {
            app: app.clone(),
            tray,
            header: Mutex::new(None),
        })
    }

    /// The tray for the tracking runner, or a tray that shows nothing when it cannot be
    /// created: the app still runs, from its window. The presence says which of the two it is.
    pub fn view(app: &AppHandle<R>) -> (Box<dyn TrayView + Send>, TrayPresence) {
        match Self::create(app) {
            Ok(tray) => (Box::new(tray), TrayPresence(true)),
            Err(error) => {
                eprintln!("{TRAY_CREATE_FAILED}{error}");
                (Box::new(NoTray), TrayPresence(false))
            }
        }
    }

    /// Drawn as a template image on macOS, so the menu bar recolors it; as-is elsewhere.
    fn glyph() -> Image<'static> {
        let rgba = TrayGlyph::rgba(TRAY_GLYPH_SIZE, TrayGlyph::platform_rgb());
        Image::new_owned(rgba, TRAY_GLYPH_SIZE, TRAY_GLYPH_SIZE)
    }

    fn set_menu(&self, menu: &TrayMenu) -> tauri::Result<()> {
        let parts = TrayMenuBuilder::build(&self.app, menu)?;
        self.tray.set_menu(Some(parts.menu))?;
        *self.lock_header() = parts.header;
        Ok(())
    }

    fn set_header(&self, description: &str, detail: &str) -> tauri::Result<()> {
        // Cloned out so the lock is not held across the set_text calls.
        let items = self
            .lock_header()
            .as_ref()
            .map(|header| (header.description.clone(), header.detail.clone()));
        if let Some((line, detail_line)) = items {
            line.set_text(MenuLabel::literal(description))?;
            detail_line.set_text(MenuLabel::literal(detail))?;
        }
        Ok(())
    }

    /// A poisoned lock still holds usable menu items, so it is taken over.
    fn lock_header(&self) -> std::sync::MutexGuard<'_, Option<TrayHeaderItems<R>>> {
        self.header
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl<R: Runtime> TrayView for TauriTray<R> {
    fn apply(&self, change: &TrayChange) {
        let applied = match change {
            TrayChange::Menu(menu) => self.set_menu(menu),
            TrayChange::Header {
                description,
                detail,
            } => self.set_header(description, detail),
            TrayChange::Title(title) => self.tray.set_title(title.as_deref()),
            TrayChange::Tooltip(tooltip) => self.tray.set_tooltip(Some(tooltip)),
        };
        if let Err(error) = applied {
            eprintln!("{TRAY_UPDATE_FAILED}{error}");
        }
    }
}

/// Stands in for a tray that could not be created.
struct NoTray;

impl TrayView for NoTray {
    fn apply(&self, _change: &TrayChange) {}
}
