/// Whether a tray icon was created at start-up. Without one, closing the window is the only
/// way out, so it must quit the app instead of hiding it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrayPresence(pub bool);

impl TrayPresence {
    pub fn hides_on_close(self) -> bool {
        self.0
    }
}
