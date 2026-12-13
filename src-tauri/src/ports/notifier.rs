use crate::types::Notice;

/// Shows a desktop notification.
pub trait Notifier {
    fn notify(&self, notice: &Notice);
}
