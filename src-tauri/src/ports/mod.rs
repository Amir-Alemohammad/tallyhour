//! What the tracking loop needs from the OS and the store, as traits: the adapters live in
//! `platform/` and the tests use fakes.

mod idle_source;
mod notifier;
mod snapshot_source;
mod tray_view;
mod ui_signal;

pub use idle_source::IdleSource;
pub use notifier::Notifier;
pub use snapshot_source::SnapshotSource;
pub use tray_view::TrayView;
pub use ui_signal::UiSignal;
