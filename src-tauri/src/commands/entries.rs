use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::EntryService;
use crate::types::{EntryFields, EntryView, Now, RecentEntries, SpanInput, WeekTotal};

#[tauri::command(rename_all = "snake_case")]
pub fn create_entry(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    fields: EntryFields,
    span: SpanInput,
) -> Result<EntryView, AppError> {
    state.with_db(|db| EntryService::new(db, &*zone).create(&fields, &span))
}

#[tauri::command(rename_all = "snake_case")]
pub fn update_entry(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    id: i64,
    fields: EntryFields,
    span: Option<SpanInput>,
) -> Result<EntryView, AppError> {
    state.with_db(|db| EntryService::new(db, &*zone).update(id, &fields, span.as_ref()))
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_entry(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    id: i64,
) -> Result<EntryView, AppError> {
    state.with_db(|db| EntryService::new(db, &*zone).delete(id))
}

#[tauri::command(rename_all = "snake_case")]
pub fn restore_entry(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    fields: EntryFields,
    start_utc_ms: i64,
    end_utc_ms: i64,
) -> Result<EntryView, AppError> {
    state.with_db(|db| EntryService::new(db, &*zone).restore(&fields, start_utc_ms, end_utc_ms))
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_recent(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    days: u32,
) -> Result<RecentEntries, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| EntryService::new(db, &*zone).recent(now.today, days))
}

#[tauri::command(rename_all = "snake_case")]
pub fn week_total(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
) -> Result<WeekTotal, AppError> {
    let now = Now::current(&*zone);
    state.with_db(|db| EntryService::new(db, &*zone).week_total(now.today))
}
