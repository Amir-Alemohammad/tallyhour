//! Application wiring: shared state, the command list and the Tauri builder.

mod app_builder;
mod app_state;
mod command_registry;

pub use app_builder::AppBuilder;
pub use app_state::AppState;
pub use command_registry::CommandRegistry;
