use std::collections::BTreeMap;

use tallyhour_core::constants::MAX_REQUIRED_HOURS;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::YearMonth;

use crate::database::Database;
use crate::error::StoreError;

pub struct MonthOverrideRepo<'a> {
    db: &'a Database,
}

impl<'a> MonthOverrideRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        MonthOverrideRepo { db }
    }

    /// Upserts the required hours for one month.
    pub fn set(&self, ym: YearMonth, hours: u32) -> Result<(), StoreError> {
        if hours > MAX_REQUIRED_HOURS {
            return Err(StoreError::InvalidOverride(hours));
        }
        self.db.conn().execute(
            "INSERT INTO month_overrides (year_month, required_hours) VALUES (?1, ?2)
             ON CONFLICT(year_month) DO UPDATE SET required_hours = excluded.required_hours",
            (ym.to_string(), hours),
        )?;
        Ok(())
    }

    pub fn remove(&self, ym: YearMonth) -> Result<(), StoreError> {
        self.db.conn().execute(
            "DELETE FROM month_overrides WHERE year_month = ?1",
            [ym.to_string()],
        )?;
        Ok(())
    }

    pub fn list(&self) -> Result<BTreeMap<YearMonth, u32>, StoreError> {
        let mut stmt = self
            .db
            .conn()
            .prepare("SELECT year_month, required_hours FROM month_overrides")?;
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, u32>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        rows.into_iter()
            .map(|(ym, hours)| Ok((ym.parse::<YearMonth>()?, hours)))
            .collect()
    }

    pub fn required_hours(&self, default_hours: u32) -> Result<RequiredHours, StoreError> {
        Ok(RequiredHours::new(default_hours, self.list()?))
    }
}
