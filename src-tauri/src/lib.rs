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

use app::AppBuilder;

pub fn run() {
    AppBuilder::build(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("error while running Tallyhour");
}
