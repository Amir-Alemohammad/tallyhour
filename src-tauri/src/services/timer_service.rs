use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::EntryId;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::view_factory::ViewFactory;
use crate::errors::AppError;
use crate::types::{EntryFields, EntryView};

/// Starts, stops and edits the one running entry.
pub struct TimerService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> TimerService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> TimerService<'a> {
        TimerService { db, zone }
    }

    pub fn running(&self) -> Result<Option<EntryView>, AppError> {
        let running = EntryRepo::new(self.db).running()?;
        self.view_of(running.as_ref())
    }

    /// Stops any running entry first.
    pub fn start(&self, fields: &EntryFields, now_ms: i64) -> Result<EntryView, AppError> {
        let started = EntryRepo::new(self.db).start_timer(&fields.draft(now_ms, None), now_ms)?;
        Ok(ViewFactory::load(self.db, self.zone)?.view(&started))
    }

    pub fn stop(&self, now_ms: i64) -> Result<Option<EntryView>, AppError> {
        let stopped = EntryRepo::new(self.db).stop_timer(now_ms)?;
        self.view_of(stopped.as_ref())
    }

    pub fn discard(&self) -> Result<bool, AppError> {
        Ok(EntryRepo::new(self.db).discard_running()?)
    }

    /// Changes the running entry's fields; its start stays and it stays open.
    pub fn update_running(&self, fields: &EntryFields) -> Result<Option<EntryView>, AppError> {
        let repo = EntryRepo::new(self.db);
        let Some(running) = repo.running()? else {
            return Ok(None);
        };
        let updated = repo.update(running.id, &fields.draft(running.start_utc_ms, None))?;
        self.view_of(Some(&updated))
    }

    /// Starts a timer with the fields of an earlier entry.
    pub fn continue_entry(&self, id: i64, now_ms: i64) -> Result<EntryView, AppError> {
        let entry = EntryRepo::new(self.db).get(EntryId(id))?;
        self.start(&EntryFields::of_entry(&entry), now_ms)
    }

    fn view_of(&self, entry: Option<&TimeEntry>) -> Result<Option<EntryView>, AppError> {
        let Some(entry) = entry else {
            return Ok(None);
        };
        Ok(Some(ViewFactory::load(self.db, self.zone)?.view(entry)))
    }
}
