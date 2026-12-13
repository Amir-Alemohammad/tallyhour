use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::{PeriodService, ReportService};
use crate::types::{Now, PeriodInput, PeriodView, PresetView, ReportQuery, ReportView};

#[tauri::command(rename_all = "snake_case")]
pub fn get_report(state: State<'_, AppState>, query: ReportQuery) -> Result<ReportView, AppError> {
    state.with_db(|db| ReportService::new(db, &SystemZone).report(&query))
}

#[tauri::command(rename_all = "snake_case")]
pub fn report_presets() -> Vec<PresetView> {
    PeriodService::presets(Now::system().today)
}

#[tauri::command(rename_all = "snake_case")]
pub fn shift_period(period: PeriodInput, direction: i32) -> Result<PeriodView, AppError> {
    PeriodService::shift(&period, direction)
}
