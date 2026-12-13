use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::TimerService;
use crate::types::{EntryFields, EntryView, Now};

#[tauri::command(rename_all = "snake_case")]
pub fn get_running(state: State<'_, AppState>) -> Result<Option<EntryView>, AppError> {
    state.with_db(|db| TimerService::new(db, &SystemZone).running())
}

#[tauri::command(rename_all = "snake_case")]
pub fn start_timer(state: State<'_, AppState>, fields: EntryFields) -> Result<EntryView, AppError> {
    let now = Now::system();
    state.with_db(|db| TimerService::new(db, &SystemZone).start(&fields, now.utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn stop_timer(state: State<'_, AppState>) -> Result<Option<EntryView>, AppError> {
    let now = Now::system();
    state.with_db(|db| TimerService::new(db, &SystemZone).stop(now.utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn discard_timer(state: State<'_, AppState>) -> Result<bool, AppError> {
    state.with_db(|db| TimerService::new(db, &SystemZone).discard())
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_running(
    state: State<'_, AppState>,
    fields: EntryFields,
) -> Result<Option<EntryView>, AppError> {
    state.with_db(|db| TimerService::new(db, &SystemZone).update_running(&fields))
}

#[tauri::command(rename_all = "snake_case")]
pub fn continue_entry(state: State<'_, AppState>, id: i64) -> Result<EntryView, AppError> {
    let now = Now::system();
    state.with_db(|db| TimerService::new(db, &SystemZone).continue_entry(id, now.utc_ms))
}
