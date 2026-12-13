use chrono::Duration;
use tallyhour_core::calendar::WorkCalendar;
use tallyhour_core::constants::DAYS_PER_WEEK;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::view_factory::ViewFactory;
use super::EntriesInPeriod;
use crate::constants::MAX_WEEK_OFFSET;
use crate::errors::AppError;
use crate::types::{CalendarWeekView, Now};
use crate::views::CalendarWeekMapper;

/// Builds the Calendar screen's week.
pub struct CalendarService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> CalendarService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> CalendarService<'a> {
        CalendarService { db, zone }
    }

    /// The week `offset` weeks from the one holding today; the offset is clamped.
    pub fn week(&self, offset: i32, now: Now) -> Result<CalendarWeekView, AppError> {
        let offset = offset.clamp(-MAX_WEEK_OFFSET, MAX_WEEK_OFFSET);
        let period = Self::week_period(offset, &now)?;
        let entries = self.entries(&period)?;
        let factory = ViewFactory::load(self.db, self.zone)?;
        let mapper = factory.mapper();
        Ok(
            CalendarWeekMapper::new(&mapper, self.zone, now.today, now.utc_ms)
                .map(offset, &period, &entries),
        )
    }

    fn week_period(offset: i32, now: &Now) -> Result<Period, AppError> {
        let monday =
            WorkCalendar::monday_of(now.today) + Duration::days(DAYS_PER_WEEK * i64::from(offset));
        Ok(Period::new(
            monday,
            monday + Duration::days(DAYS_PER_WEEK - 1),
        )?)
    }

    /// The week's finished entries plus the running one when it starts inside the week.
    fn entries(&self, period: &Period) -> Result<Vec<TimeEntry>, AppError> {
        let mut entries = EntriesInPeriod::finished(self.db, self.zone, period)?;
        let running = EntryRepo::new(self.db).running()?;
        entries.extend(
            running.filter(|entry| period.contains(self.zone.local(entry.start_utc_ms).date())),
        );
        Ok(entries)
    }
}
