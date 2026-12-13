use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::CatalogService;
use crate::types::{ProjectView, TagView};

#[tauri::command(rename_all = "snake_case")]
pub fn list_projects(
    state: State<'_, AppState>,
    include_archived: bool,
) -> Result<Vec<ProjectView>, AppError> {
    state.with_db(|db| CatalogService::new(db).projects(include_archived))
}

#[tauri::command(rename_all = "snake_case")]
pub fn list_tags(state: State<'_, AppState>) -> Result<Vec<TagView>, AppError> {
    state.with_db(|db| CatalogService::new(db).tags())
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_project(state: State<'_, AppState>, name: String) -> Result<ProjectView, AppError> {
    state.with_db(|db| CatalogService::new(db).create_project(&name))
}

#[tauri::command(rename_all = "snake_case")]
pub fn create_tag(state: State<'_, AppState>, name: String) -> Result<TagView, AppError> {
    state.with_db(|db| CatalogService::new(db).create_tag(&name))
}
