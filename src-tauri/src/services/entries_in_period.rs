use tallyhour_core::period_range::PeriodRange;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use crate::errors::AppError;

/// Finds entries by the local date they start on.
pub struct EntriesInPeriod;

impl EntriesInPeriod {
    /// Finished entries whose local start date is inside `period`.
    pub fn finished(
        db: &Database,
        zone: &dyn LocalZone,
        period: &Period,
    ) -> Result<Vec<TimeEntry>, AppError> {
        let (from, to) = PeriodRange::utc_bounds(period);
        let entries = EntryRepo::new(db).list_between(from, to)?;
        Ok(entries
            .into_iter()
            .filter(|entry| entry.end_utc_ms.is_some())
            .filter(|entry| period.contains(zone.local(entry.start_utc_ms).date()))
            .collect())
    }
}
