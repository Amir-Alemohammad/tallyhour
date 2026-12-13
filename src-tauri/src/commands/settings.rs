use tallyhour_core::types::ThemeChoice;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::{SettingsService, ThemeService};
use crate::types::{SettingsForm, SettingsSaveResult};

#[tauri::command(rename_all = "snake_case")]
pub fn get_theme(state: State<'_, AppState>) -> Result<ThemeChoice, AppError> {
    state.with_db(|db| ThemeService::new(db).theme())
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_theme(state: State<'_, AppState>, theme: ThemeChoice) -> Result<ThemeChoice, AppError> {
    state.with_db(|db| ThemeService::new(db).set_theme(theme))
}

#[tauri::command(rename_all = "snake_case")]
pub fn get_settings(state: State<'_, AppState>) -> Result<SettingsForm, AppError> {
    state.with_db(|db| SettingsService::new(db).form())
}

#[tauri::command(rename_all = "snake_case")]
pub fn save_settings(
    state: State<'_, AppState>,
    form: SettingsForm,
) -> Result<SettingsSaveResult, AppError> {
    state.with_db(|db| SettingsService::new(db).save(&form))
}

/// Needs no database lock: the path is fixed when the app opens.
#[tauri::command(rename_all = "snake_case")]
pub fn get_database_path(state: State<'_, AppState>) -> String {
    state.db_path().display().to_string()
}
