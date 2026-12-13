use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::services::{IdleService, TimerService};
use tallyhour_lib::types::{EntryFields, EntryView, IdlePeriod};
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::projects::ProjectRepo;

use super::{fields, migrated, utc};

/// A database with entry 1 "Sprint" on "Platform API" running since 09:00 on
/// Wednesday December 9, 2026, read in UTC.
pub struct IdleDesk {
    pub db: Database,
    pub zone: FixedOffsetZone,
}

impl IdleDesk {
    pub fn new() -> IdleDesk {
        let db = migrated();
        let zone = FixedOffsetZone::new(0);
        let project = ProjectRepo::new(&db)
            .create("Platform API", "#4C8DFF", true, None)
            .unwrap();
        let sprint = EntryFields {
            project_id: Some(project.id.0),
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
            entry_id: 1,
            since_ms,
            back_ms,
        }
    }

    pub fn service(&self) -> IdleService<'_> {
        IdleService::new(&self.db, &self.zone)
    }

    pub fn running(&self) -> Option<EntryView> {
        TimerService::new(&self.db, &self.zone).running().unwrap()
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
