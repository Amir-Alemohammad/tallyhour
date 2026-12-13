use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{IdleAnswer, IdleInbox, IdleService, TimerService};
use tallyhour_lib::types::{
    EntryFields, EntryKey, EntryView, IdleChoice, IdlePeriod, IdlePromptView,
};
use tallyhour_lib::views::IdlePromptMapper;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;

use super::{fields, migrated, utc};

/// A database with entry 1 "Sprint" on "Platform API", tagged "backend" and not billable,
/// running since 09:00 on Wednesday December 9, 2026, read in UTC.
pub struct IdleDesk {
    pub db: Database,
    pub zone: FixedOffsetZone,
}

impl IdleDesk {
    /// The refusal of an answer about an entry that no longer runs.
    pub const STALE: &str = "The timer changed since you were away, so nothing was removed";

    pub fn new() -> IdleDesk {
        let db = migrated();
        let zone = FixedOffsetZone::new(0);
        let project = ProjectRepo::new(&db)
            .create("Platform API", "#4C8DFF", true, None)
            .unwrap();
        let tag = TagRepo::new(&db).create("backend").unwrap();
        let sprint = EntryFields {
            project_id: Some(project.id.0),
            tag_ids: vec![tag.id.0],
            billable: false,
            ..fields("Sprint")
        };
        TimerService::new(&db, &zone)
            .start(&sprint, Self::at(9, 0))
            .unwrap();
        IdleDesk { db, zone }
    }

    /// UTC epoch milliseconds at `h:m` on December 9, 2026.
    pub fn at(h: u32, m: u32) -> i64 {
        utc(2026, 12, 9, h, m)
    }

    /// The away period of the running entry from `since` to `back`, each `(hour, minute)` on
    /// December 9.
    pub fn period(since: (u32, u32), back: (u32, u32)) -> IdlePeriod {
        Self::span(Self::at(since.0, since.1), Self::at(back.0, back.1))
    }

    /// The away period of the running entry between two instants.
    pub fn span(since_ms: i64, back_ms: i64) -> IdlePeriod {
        IdlePeriod {
            entry: EntryKey {
                id: 1,
                start_ms: Self::at(9, 0),
            },
            since_ms,
            back_ms,
        }
    }

    pub fn service(&self) -> IdleService<'_> {
        IdleService::new(&self.db, &self.zone)
    }

    /// Puts the prompt about `period` on the running entry into `inbox`, as the tracking
    /// loop does, and gives the prompt as the UI receives it.
    pub fn ask(&self, inbox: &IdleInbox, period: IdlePeriod) -> IdlePromptView {
        let running = self.running().unwrap();
        inbox
            .put(period, |prompt_id| {
                IdlePromptMapper::view(prompt_id, &period, &running, &self.zone)
            })
            .unwrap()
    }

    /// Answers prompt `prompt_id` in `inbox`, as the `resolve_idle` command does.
    pub fn answer(
        &self,
        inbox: &IdleInbox,
        prompt_id: i64,
        choice: IdleChoice,
        now_ms: i64,
    ) -> Result<Option<EntryView>, AppError> {
        IdleAnswer::new(inbox, &self.db, &self.zone).resolve(prompt_id, choice, now_ms)
    }

    /// Renames the entries table away, so every entry read fails until `mend_entries`.
    pub fn break_entries(&self) {
        self.db
            .conn()
            .execute_batch("ALTER TABLE entries RENAME TO entries_away")
            .unwrap();
    }

    pub fn mend_entries(&self) {
        self.db
            .conn()
            .execute_batch("ALTER TABLE entries_away RENAME TO entries")
            .unwrap();
    }

    pub fn running(&self) -> Option<EntryView> {
        TimerService::new(&self.db, &self.zone).running().unwrap()
    }

    /// Discards the running entry and starts "Other" at `start_ms`; the store hands id 1
    /// out again.
    pub fn restart(&self, start_ms: i64) -> EntryView {
        let timer = TimerService::new(&self.db, &self.zone);
        timer.discard().unwrap();
        timer.start(&fields("Other"), start_ms).unwrap()
    }

    pub fn stop(&self, now_ms: i64) {
        TimerService::new(&self.db, &self.zone)
            .stop(now_ms)
            .unwrap();
    }

    /// How many entries are stored, running or finished.
    pub fn entry_count(&self) -> usize {
        EntryRepo::new(&self.db)
            .list_between(i64::MIN, i64::MAX)
            .unwrap()
            .len()
    }
}
