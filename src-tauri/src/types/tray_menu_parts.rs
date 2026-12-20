use tauri::menu::{MenuItem, PredefinedMenuItem};
use tauri::Runtime;

/// Every item either tray menu shape uses, built once. The idle menu shows some of them, the
/// tracking menu others, so a change of shape only moves these same items in and out.
pub struct TrayMenuItems<R: Runtime> {
    pub start: MenuItem<R>,
    pub stop: MenuItem<R>,
    pub open: MenuItem<R>,
    pub quit: MenuItem<R>,
    /// The disabled lines at the top of the tracking menu.
    pub description: MenuItem<R>,
    pub detail: MenuItem<R>,
    pub first_separator: PredefinedMenuItem<R>,
    pub second_separator: PredefinedMenuItem<R>,
}
