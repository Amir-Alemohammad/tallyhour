use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Runtime};

use super::no_tray::NoTray;
use super::{TrayGlyph, TrayMenuShape};
use crate::app::TrayActions;
use crate::constants::{
    TRAY_CREATE_FAILED, TRAY_GLYPH_SIZE, TRAY_ID, TRAY_TOOLTIP, TRAY_UPDATE_FAILED,
};
use crate::ports::TrayView;
use crate::types::{TrayChange, TrayPresence};

/// The tray icon and its menu.
///
/// The tooltip is kept for macOS and StatusNotifier hosts that show it, but it does nothing on
/// Linux AppIndicator (Tauri without `linux-ksni`); there the title carries the elapsed time.
pub struct TauriTray<R: Runtime> {
    tray: TrayIcon<R>,
    /// The one menu given to the tray; its shape changes in place.
    menu: TrayMenuShape<R>,
}

impl<R: Runtime> TauriTray<R> {
    /// Creates the tray with the idle menu; menu clicks go to `TrayActions`.
    pub fn create(app: &AppHandle<R>) -> tauri::Result<TauriTray<R>> {
        let menu = TrayMenuShape::new(app)?;
        let tray = TrayIconBuilder::with_id(TRAY_ID)
            .icon_templated(Self::glyph())
            .show_menu_on_left_click(true)
            .tooltip(TRAY_TOOLTIP)
            .menu(menu.menu())
            .on_menu_event(|app, event| TrayActions::handle(app, event.id().as_ref()))
            .build(app)?;
        Ok(TauriTray { tray, menu })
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
}

impl<R: Runtime> TrayView for TauriTray<R> {
    fn apply(&self, change: &TrayChange) {
        let applied = match change {
            TrayChange::Menu(menu) => self.menu.show(menu),
            TrayChange::Header {
                description,
                detail,
            } => self.menu.set_header(description, detail),
            TrayChange::Title(title) => self.tray.set_title(title.as_deref()),
            TrayChange::Tooltip(tooltip) => self.tray.set_tooltip(Some(tooltip)),
        };
        if let Err(error) = applied {
            eprintln!("{TRAY_UPDATE_FAILED}{error}");
        }
    }
}
