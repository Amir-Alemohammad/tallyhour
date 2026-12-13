//! The OS adapters behind the ports. This is the only place that branches on the platform.

#[cfg(target_os = "macos")]
mod mac_idle;
#[cfg(target_os = "linux")]
mod mutter_idle;
mod no_idle;
mod outage_log;
mod state_snapshots;
mod system_idle;
mod tauri_notifier;

#[cfg(target_os = "linux")]
pub use mutter_idle::MutterIdle;
pub use outage_log::OutageLog;
pub use state_snapshots::StateSnapshots;
pub use system_idle::SystemIdle;
pub use tauri_notifier::TauriNotifier;
