use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;

use super::idle_inbox::IdleInbox;
use super::idle_service::IdleService;
use crate::constants::IDLE_PROMPT_STALE;
use crate::errors::AppError;
use crate::types::{EntryView, IdleChoice};

/// Answers the waiting idle prompt. The prompt leaves the inbox only once its answer is
/// settled (carried out, or refused as stale), so a failed write leaves it to be answered
/// again; an answer that names another prompt is refused as stale and changes nothing.
pub struct IdleAnswer<'a> {
    inbox: &'a IdleInbox,
    service: IdleService<'a>,
}

impl<'a> IdleAnswer<'a> {
    pub fn new(inbox: &'a IdleInbox, db: &'a Database, zone: &'a dyn LocalZone) -> IdleAnswer<'a> {
        IdleAnswer {
            inbox,
            service: IdleService::new(db, zone),
        }
    }

    /// Applies `choice` to prompt `prompt_id`, as `IdleService::resolve` does.
    pub fn resolve(
        &self,
        prompt_id: i64,
        choice: IdleChoice,
        now_ms: i64,
    ) -> Result<Option<EntryView>, AppError> {
        let result = self
            .service
            .resolve(self.inbox.period_of(prompt_id), choice, now_ms);
        if Self::settled(&result) {
            self.inbox.take_if(prompt_id);
        }
        result
    }

    /// Carried out, or refused because the timer changed: asking again cannot help.
    fn settled(result: &Result<Option<EntryView>, AppError>) -> bool {
        match result {
            Ok(_) => true,
            Err(AppError::InvalidInput(message)) => message == IDLE_PROMPT_STALE,
            Err(_) => false,
        }
    }
}
