use chrono::{Days, NaiveDate};
use tallyhour_core::calendar::WorkCalendar;
use tallyhour_core::period_range::PeriodRange;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::EntryId;
use tallyhour_core::types::{LocalSpan, Period};
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::view_factory::ViewFactory;
use crate::constants::{MAX_RECENT_DAYS, RUNNING_ENTRY_SPAN};
use crate::errors::AppError;
use crate::types::{EntryFields, EntryView, RecentEntries, SpanInput, WeekTotal};
use crate::views::RecentEntriesBuilder;

/// Creates, edits, deletes and lists finished entries.
pub struct EntryService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> EntryService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> EntryService<'a> {
        EntryService { db, zone }
    }

    pub fn create(&self, fields: &EntryFields, span: &SpanInput) -> Result<EntryView, AppError> {
        let (start, end) = self.resolve(span)?;
        self.restore(fields, start, end)
    }

    /// Without a span the stored start and end stay as they are.
    pub fn update(
        &self,
        id: i64,
        fields: &EntryFields,
        span: Option<&SpanInput>,
    ) -> Result<EntryView, AppError> {
        let repo = EntryRepo::new(self.db);
        let existing = repo.get(EntryId(id))?;
        let (start, end) = match span {
            None => (existing.start_utc_ms, existing.end_utc_ms),
            Some(_) if existing.end_utc_ms.is_none() => {
                return Err(AppError::InvalidInput(RUNNING_ENTRY_SPAN.to_string()))
            }
            Some(span) => {
                let (start, end) = self.resolve(span)?;
                (start, Some(end))
            }
        };
        let updated = repo.update(existing.id, &fields.draft(start, end))?;
        self.view_of(&updated)
    }

    /// Returns the deleted entry so the UI can offer Undo.
    pub fn delete(&self, id: i64) -> Result<EntryView, AppError> {
        let repo = EntryRepo::new(self.db);
        let entry = repo.get(EntryId(id))?;
        let view = self.view_of(&entry)?;
        repo.delete(entry.id)?;
        Ok(view)
    }

    /// Creates an entry with exactly these times.
    pub fn restore(
        &self,
        fields: &EntryFields,
        start_utc_ms: i64,
        end_utc_ms: i64,
    ) -> Result<EntryView, AppError> {
        let created =
            EntryRepo::new(self.db).create(&fields.draft(start_utc_ms, Some(end_utc_ms)))?;
        self.view_of(&created)
    }

    pub fn recent(&self, today: NaiveDate, day_count: u32) -> Result<RecentEntries, AppError> {
        let day_count = day_count.clamp(1, MAX_RECENT_DAYS);
        let first_day = Self::first_day(today, day_count);
        let period = Period::new(first_day, today)?;
        let (from, to) = PeriodRange::utc_bounds(&period);
        let repo = EntryRepo::new(self.db);
        let entries = repo.list_between(from, to)?;
        let has_more = day_count < MAX_RECENT_DAYS
            && repo
                .earliest_start()?
                .is_some_and(|start| self.zone.local(start).date() < first_day);
        let factory = ViewFactory::load(self.db, self.zone)?;
        Ok(RecentEntriesBuilder::build(
            &entries,
            &factory.mapper(),
            self.zone,
            today,
            day_count,
            has_more,
        ))
    }

    /// Minutes of finished entries starting this week; the UI adds the running time.
    pub fn week_total(&self, today: NaiveDate) -> Result<WeekTotal, AppError> {
        let monday = WorkCalendar::monday_of(today);
        let sunday = monday + Days::new(6);
        let (from, to) = PeriodRange::utc_bounds(&Period::new(monday, sunday)?);
        let minutes = EntryRepo::new(self.db)
            .list_between(from, to)?
            .iter()
            .filter(|entry| (monday..=sunday).contains(&self.zone.local(entry.start_utc_ms).date()))
            .filter_map(TimeEntry::minutes)
            .sum();
        Ok(WeekTotal { minutes })
    }

    fn resolve(&self, span: &SpanInput) -> Result<(i64, i64), AppError> {
        let local = LocalSpan::parse(&span.date, &span.from, &span.to)?;
        Ok(local.to_utc(self.zone)?)
    }

    fn first_day(today: NaiveDate, day_count: u32) -> NaiveDate {
        let back = Days::new(u64::from(day_count - 1));
        today.checked_sub_days(back).unwrap_or(NaiveDate::MIN)
    }

    fn view_of(&self, entry: &TimeEntry) -> Result<EntryView, AppError> {
        Ok(ViewFactory::load(self.db, self.zone)?.view(entry))
    }
}
