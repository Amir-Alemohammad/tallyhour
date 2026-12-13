use std::collections::HashMap;

use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::{Period, YearMonth};
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

use super::entries_in_period::EntriesInPeriod;
use crate::errors::AppError;

/// Finished minutes per project.
pub struct ProjectHours;

impl ProjectHours {
    /// Minutes of entries that start in `month` by the local date.
    pub fn month(
        db: &Database,
        zone: &dyn LocalZone,
        month: YearMonth,
    ) -> Result<HashMap<ProjectId, i64>, AppError> {
        let period = Period::new(month.first_day(), month.last_day())?;
        let mut minutes = HashMap::new();
        for entry in EntriesInPeriod::finished(db, zone, &period)? {
            if let (Some(project), Some(entry_minutes)) =
                (entry.project_id, TimeEntry::minutes(&entry))
            {
                *minutes.entry(project).or_insert(0) += entry_minutes;
            }
        }
        Ok(minutes)
    }

    /// Minutes over all time.
    pub fn all_time(db: &Database) -> Result<HashMap<ProjectId, i64>, AppError> {
        Ok(EntryRepo::new(db).minutes_by_project()?)
    }
}
