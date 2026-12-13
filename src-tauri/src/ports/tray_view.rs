use crate::types::TrayChange;

/// Applies one change to the tray icon, title or menu.
pub trait TrayView {
    fn apply(&self, change: &TrayChange);
}
