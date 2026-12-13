use tallyhour_core::types::ThemeChoice;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::ThemeService;

#[tauri::command(rename_all = "snake_case")]
pub fn get_theme(state: State<'_, AppState>) -> Result<ThemeChoice, AppError> {
    state.with_db(|db| ThemeService::new(db).theme())
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_theme(state: State<'_, AppState>, theme: ThemeChoice) -> Result<ThemeChoice, AppError> {
    state.with_db(|db| ThemeService::new(db).set_theme(theme))
}
