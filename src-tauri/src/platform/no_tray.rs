use crate::ports::TrayView;
use crate::types::TrayChange;

/// Stands in for a tray that could not be created.
pub struct NoTray;

impl TrayView for NoTray {
    fn apply(&self, _change: &TrayChange) {}
}
