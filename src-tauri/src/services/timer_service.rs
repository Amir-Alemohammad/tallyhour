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
        ViewFactory::view_of_option(self.db, self.zone, running.as_ref())
    }

    /// Stops any running entry first.
    pub fn start(&self, fields: &EntryFields, now_ms: i64) -> Result<EntryView, AppError> {
        let started = EntryRepo::new(self.db).start_timer(&fields.draft(now_ms, None), now_ms)?;
        ViewFactory::view_of(self.db, self.zone, &started)
    }

    pub fn stop(&self, now_ms: i64) -> Result<Option<EntryView>, AppError> {
        let stopped = EntryRepo::new(self.db).stop_timer(now_ms)?;
        ViewFactory::view_of_option(self.db, self.zone, stopped.as_ref())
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
        ViewFactory::view_of(self.db, self.zone, &updated).map(Some)
    }

    /// Starts a timer with the fields of an earlier entry.
    pub fn continue_entry(&self, id: i64, now_ms: i64) -> Result<EntryView, AppError> {
        let entry = EntryRepo::new(self.db).get(EntryId(id))?;
        self.start(&EntryFields::of_entry(&entry), now_ms)
    }

    /// The tray's Start: keeps a running timer, else continues the latest finished entry,
    /// else starts a blank one.
    pub fn start_last(&self, now_ms: i64) -> Result<EntryView, AppError> {
        if let Some(running) = self.running()? {
            return Ok(running);
        }
        match EntryRepo::new(self.db).latest_finished()? {
            Some(latest) => self.continue_entry(latest.id.0, now_ms),
            None => self.start(&EntryFields::blank(), now_ms),
        }
    }
}
