pub mod app;
pub mod commands;
pub mod constants;
pub mod errors;
pub mod paths;
pub mod platform;
pub mod ports;
pub mod services;
pub mod types;
pub mod views;

use app::{AppBuilder, WindowPolicy};

pub fn run() {
    AppBuilder::build(tauri::Builder::default())
        .build(tauri::generate_context!())
        .expect("error while building Tallyhour")
        .run(WindowPolicy::on_run_event);
}
