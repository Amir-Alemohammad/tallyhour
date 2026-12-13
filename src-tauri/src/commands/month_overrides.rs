use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::MonthOverrideService;
use crate::types::MonthOverrideView;

#[tauri::command(rename_all = "snake_case")]
pub fn list_month_overrides(
    state: State<'_, AppState>,
) -> Result<Vec<MonthOverrideView>, AppError> {
    state.with_db(|db| MonthOverrideService::new(db).list())
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_month_override(
    state: State<'_, AppState>,
    year_month: String,
    hours: String,
) -> Result<Vec<MonthOverrideView>, AppError> {
    state.with_db(|db| MonthOverrideService::new(db).set(&year_month, &hours))
}

#[tauri::command(rename_all = "snake_case")]
pub fn remove_month_override(
    state: State<'_, AppState>,
    year_month: String,
) -> Result<Vec<MonthOverrideView>, AppError> {
    state.with_db(|db| MonthOverrideService::new(db).remove(&year_month))
}
