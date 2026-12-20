//! Application wiring: shared state, the command list, the Tauri builder, the tracking runner, the tray
//! actions, the window policy and the window state keeper.

mod app_builder;
mod app_state;
mod command_registry;
mod live_zone;
mod pending_files;
mod runner_parts;
mod tracking_runner;
mod tray_actions;
mod window_policy;
mod window_state_keeper;

pub use app_builder::AppBuilder;
pub use app_state::AppState;
pub use command_registry::CommandRegistry;
pub use live_zone::LiveZone;
pub use pending_files::PendingFiles;
pub use runner_parts::RunnerParts;
pub use tracking_runner::TrackingRunner;
pub use tray_actions::TrayActions;
pub use window_policy::WindowPolicy;
pub use window_state_keeper::WindowStateKeeper;
