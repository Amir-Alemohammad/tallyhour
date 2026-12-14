use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::{PeriodService, ReportService};
use crate::types::{Now, PeriodInput, PeriodView, PresetView, ReportQuery, ReportView};

#[tauri::command(rename_all = "snake_case")]
pub fn get_report(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    query: ReportQuery,
) -> Result<ReportView, AppError> {
    state.with_db(|db| ReportService::new(db, &*zone).report(&query))
}

#[tauri::command(rename_all = "snake_case")]
pub fn report_presets(zone: State<'_, LiveZone>) -> Vec<PresetView> {
    PeriodService::presets(Now::current(&*zone).today)
}

#[tauri::command(rename_all = "snake_case")]
pub fn shift_period(period: PeriodInput, direction: i32) -> Result<PeriodView, AppError> {
    PeriodService::shift(&period, direction)
}
