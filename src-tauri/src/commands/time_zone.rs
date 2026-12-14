use tallyhour_core::types::ZoneOption;
use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::TimeZoneService;
use crate::types::{Now, ZoneView};

#[tauri::command(rename_all = "snake_case")]
pub fn get_time_zone(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<ZoneView, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| TimeZoneService::new(db, &zone).current(now.utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_time_zones(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<Vec<ZoneOption>, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| Ok(TimeZoneService::new(db, &zone).options(now.utc_ms)))
}

/// The database lock is taken first and the zone changes inside it, after the save.
#[tauri::command(rename_all = "snake_case")]
pub fn set_time_zone(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    choice: Option<String>,
) -> Result<ZoneView, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| TimeZoneService::new(db, &zone).set(choice, now.utc_ms))
}
