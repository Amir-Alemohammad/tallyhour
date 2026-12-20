//! The OS adapters behind the ports. This is the only place that branches on the platform.

#[cfg(target_os = "macos")]
mod mac_idle;
mod menu_label;
#[cfg(target_os = "linux")]
mod mutter_idle;
mod no_idle;
mod no_tray;
mod outage_log;
#[cfg(target_os = "linux")]
mod platform_types;
mod state_snapshots;
mod system_idle;
mod tauri_notifier;
mod tauri_tray;
mod tauri_ui_signal;
mod tray_glyph;
mod tray_menu_builder;
mod tray_menu_shape;

pub use menu_label::MenuLabel;
pub use outage_log::OutageLog;
pub use state_snapshots::StateSnapshots;
pub use system_idle::SystemIdle;
pub use tauri_notifier::TauriNotifier;
pub use tauri_tray::TauriTray;
pub use tauri_ui_signal::TauriUiSignal;
pub use tray_glyph::TrayGlyph;
pub use tray_menu_builder::TrayMenuBuilder;
pub use tray_menu_shape::TrayMenuShape;
