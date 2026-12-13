use tauri::{AppHandle, Runtime};
use tauri_plugin_notification::NotificationExt;

use crate::constants::NOTIFICATION_FAILED;
use crate::ports::Notifier;
use crate::types::Notice;

/// Shows notices as desktop notifications.
pub struct TauriNotifier<R: Runtime> {
    handle: AppHandle<R>,
}

impl<R: Runtime> TauriNotifier<R> {
    pub fn new(handle: AppHandle<R>) -> TauriNotifier<R> {
        TauriNotifier { handle }
    }
}

impl<R: Runtime> Notifier for TauriNotifier<R> {
    fn notify(&self, notice: &Notice) {
        let shown = self
            .handle
            .notification()
            .builder()
            .title(&notice.title)
            .body(&notice.body)
            .show();
        if let Err(error) = shown {
            eprintln!("{NOTIFICATION_FAILED}{error}");
        }
    }
}
