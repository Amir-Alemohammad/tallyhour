use std::sync::Arc;

use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::{IdleInbox, IdleService};
use crate::types::{EntryView, IdleChoice, IdlePromptView, Now};

#[tauri::command(rename_all = "snake_case")]
pub fn pending_idle(inbox: State<'_, Arc<IdleInbox>>) -> Option<IdlePromptView> {
    inbox.pending()
}

/// Takes the waiting period first, so a stale prompt is cleared even when it is refused.
#[tauri::command(rename_all = "snake_case")]
pub fn resolve_idle(
    state: State<'_, AppState>,
    inbox: State<'_, Arc<IdleInbox>>,
    choice: IdleChoice,
) -> Result<Option<EntryView>, AppError> {
    let period = inbox.take();
    let now = Now::system();
    state.with_db(|db| IdleService::new(db, &SystemZone).resolve(period, choice, now.utc_ms))
}
