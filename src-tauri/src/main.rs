// Prevents an extra console window on Windows in release; harmless on Linux and macOS.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tallyhour_lib::run()
}
