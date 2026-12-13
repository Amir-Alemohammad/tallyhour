use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::TagService;
use crate::types::TagRowView;

#[tauri::command(rename_all = "snake_case")]
pub fn list_tag_rows(state: State<'_, AppState>) -> Result<Vec<TagRowView>, AppError> {
    state.with_db(|db| TagService::new(db).rows())
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_tag(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.with_db(|db| TagService::new(db).delete(id))
}
