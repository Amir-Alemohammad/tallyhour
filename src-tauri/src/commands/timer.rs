use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::TimerService;
use crate::types::{EntryFields, EntryView, Now};

#[tauri::command(rename_all = "snake_case")]
pub fn get_running(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<Option<EntryView>, AppError> {
    state.with_db(|db| TimerService::new(db, &*zone).running())
}

#[tauri::command(rename_all = "snake_case")]
pub fn start_timer(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    fields: EntryFields,
) -> Result<EntryView, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| TimerService::new(db, &*zone).start(&fields, now.utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn stop_timer(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<Option<EntryView>, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| TimerService::new(db, &*zone).stop(now.utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn discard_timer(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<bool, AppError> {
    state.with_db(|db| TimerService::new(db, &*zone).discard())
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_running(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    fields: EntryFields,
) -> Result<Option<EntryView>, AppError> {
    state.with_db(|db| TimerService::new(db, &*zone).update_running(&fields))
}

#[tauri::command(rename_all = "snake_case")]
pub fn continue_entry(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    id: i64,
) -> Result<EntryView, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| TimerService::new(db, &*zone).continue_entry(id, now.utc_ms))
}
