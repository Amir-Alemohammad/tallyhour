use tauri::menu::{Menu, MenuItem};
use tauri::Runtime;

/// A built tray menu, with the header items kept so their text can change each second.
pub struct TrayMenuParts<R: Runtime> {
    pub menu: Menu<R>,
    /// Present only on the tracking menu.
    pub header: Option<TrayHeaderItems<R>>,
}

/// The two disabled lines at the top of the tracking menu.
pub struct TrayHeaderItems<R: Runtime> {
    pub description: MenuItem<R>,
    pub detail: MenuItem<R>,
}
