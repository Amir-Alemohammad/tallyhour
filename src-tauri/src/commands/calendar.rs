use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::CalendarService;
use crate::types::{CalendarWeekView, Now};

#[tauri::command(rename_all = "snake_case")]
pub fn calendar_week(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    offset: i32,
) -> Result<CalendarWeekView, AppError> {
    state.with_db(|db| CalendarService::new(db, &*zone).week(offset, Now::current(&*zone)))
}
