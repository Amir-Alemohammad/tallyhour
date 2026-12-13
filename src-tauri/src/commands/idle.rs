use std::sync::Arc;

use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::{IdleAnswer, IdleInbox};
use crate::types::{EntryView, IdleChoice, IdlePromptView, Now};

#[tauri::command(rename_all = "snake_case")]
pub fn pending_idle(inbox: State<'_, Arc<IdleInbox>>) -> Option<IdlePromptView> {
    inbox.pending()
}

/// Answers prompt `prompt_id`; it stays pending when the answer fails for another reason
/// than a changed timer, so it can be answered again.
#[tauri::command(rename_all = "snake_case")]
pub fn resolve_idle(
    state: State<'_, AppState>,
    inbox: State<'_, Arc<IdleInbox>>,
    prompt_id: i64,
    choice: IdleChoice,
) -> Result<Option<EntryView>, AppError> {
    let now = Now::system();
    state.with_db(|db| {
        IdleAnswer::new(&inbox, db, &SystemZone).resolve(prompt_id, choice, now.utc_ms)
    })
}
