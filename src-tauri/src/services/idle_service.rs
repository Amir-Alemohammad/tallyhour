use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::timer_service::TimerService;
use super::view_factory::ViewFactory;
use crate::constants::IDLE_PROMPT_STALE;
use crate::errors::AppError;
use crate::types::{EntryFields, EntryView, IdleChoice, IdlePeriod};

/// Carries out the user's answer to an idle prompt on the running entry.
pub struct IdleService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> IdleService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> IdleService<'a> {
        IdleService { db, zone }
    }

    /// Applies `choice` to the away `period`. Refuses, writing nothing, when there is no
    /// period or the timer no longer runs the entry it was about. `Stop` gives `None` when
    /// the entry is discarded because no whole minute of it was worked.
    pub fn resolve(
        &self,
        period: Option<IdlePeriod>,
        choice: IdleChoice,
        now_ms: i64,
    ) -> Result<Option<EntryView>, AppError> {
        let (period, running) = self.current(period)?;
        match choice {
            IdleChoice::Keep => ViewFactory::view_of(self.db, self.zone, &running).map(Some),
            IdleChoice::Trim => self.trim(&running, &period, now_ms).map(Some),
            IdleChoice::Stop => self.stop(&running, &period),
        }
    }

    /// The period, cut to its entry's start, with the running entry it is still about.
    fn current(&self, period: Option<IdlePeriod>) -> Result<(IdlePeriod, TimeEntry), AppError> {
        match (period, EntryRepo::new(self.db).running()?) {
            (Some(period), Some(running)) if Self::is_about(&period, &running) => {
                Ok((period.within(running.start_utc_ms), running))
            }
            _ => Err(AppError::InvalidInput(IDLE_PROMPT_STALE.to_string())),
        }
    }

    /// The same entry by id and start (ids are reused after a discard), and the user came
    /// back after it started.
    fn is_about(period: &IdlePeriod, running: &TimeEntry) -> bool {
        running.id.0 == period.entry_id
            && running.start_utc_ms == period.entry_start_ms
            && period.back_ms > running.start_utc_ms
    }

    /// Moves the start forward by the time away, never past now and never back (removing
    /// idle time must not add paid time); the entry stays open.
    fn trim(
        &self,
        running: &TimeEntry,
        period: &IdlePeriod,
        now_ms: i64,
    ) -> Result<EntryView, AppError> {
        let start = (running.start_utc_ms + period.length_ms().max(0))
            .min(now_ms)
            .max(running.start_utc_ms);
        let draft = EntryFields::of_entry(running).draft(start, None);
        let trimmed = EntryRepo::new(self.db).update(running.id, &draft)?;
        ViewFactory::view_of(self.db, self.zone, &trimmed)
    }

    /// Ends the entry when the user left, or discards it when that leaves no whole minute.
    fn stop(
        &self,
        running: &TimeEntry,
        period: &IdlePeriod,
    ) -> Result<Option<EntryView>, AppError> {
        let timer = TimerService::new(self.db, self.zone);
        if DurationFormat::minutes_of(period.since_ms - running.start_utc_ms) <= 0 {
            timer.discard()?;
            return Ok(None);
        }
        timer.stop(period.since_ms)
    }
}
