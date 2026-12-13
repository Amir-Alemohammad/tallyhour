//! Application wiring: shared state, the command list, the Tauri builder and the tracking runner.

mod app_builder;
mod app_state;
mod command_registry;
mod runner_parts;
mod tracking_runner;

pub use app_builder::AppBuilder;
pub use app_state::AppState;
pub use command_registry::CommandRegistry;
pub use runner_parts::RunnerParts;
pub use tracking_runner::TrackingRunner;
