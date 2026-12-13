use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::ProjectService;
use crate::types::{Now, ProjectInput, ProjectView, ProjectsPage};

#[tauri::command(rename_all = "snake_case")]
pub fn get_projects_page(
    state: State<'_, AppState>,
    include_archived: bool,
) -> Result<ProjectsPage, AppError> {
    let today = Now::system().today;
    state.with_db(|db| ProjectService::new(db, &SystemZone).page(include_archived, today))
}

#[tauri::command(rename_all = "snake_case")]
pub fn add_project(
    state: State<'_, AppState>,
    input: ProjectInput,
) -> Result<ProjectView, AppError> {
    state.with_db(|db| ProjectService::new(db, &SystemZone).add(&input))
}

#[tauri::command(rename_all = "snake_case")]
pub fn edit_project(
    state: State<'_, AppState>,
    id: i64,
    input: ProjectInput,
) -> Result<ProjectView, AppError> {
    state.with_db(|db| ProjectService::new(db, &SystemZone).edit(id, &input))
}

#[tauri::command(rename_all = "snake_case")]
pub fn set_project_archived(
    state: State<'_, AppState>,
    id: i64,
    archived: bool,
) -> Result<ProjectView, AppError> {
    state.with_db(|db| ProjectService::new(db, &SystemZone).set_archived(id, archived))
}

#[tauri::command(rename_all = "snake_case")]
pub fn delete_project(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    state.with_db(|db| ProjectService::new(db, &SystemZone).delete(id))
}
