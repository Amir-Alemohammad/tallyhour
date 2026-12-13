use tallyhour_core::constants::{MAX_REQUIRED_HOURS, MIN_OVERRIDE_HOURS};
use tallyhour_core::settings_messages::SettingsMessages;
use tallyhour_core::types::YearMonth;
use tallyhour_store::database::Database;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;

use super::InputRules;
use crate::constants::PICK_A_MONTH;
use crate::errors::AppError;
use crate::types::MonthOverrideView;

/// Months that use their own required hours instead of the default.
pub struct MonthOverrideService<'a> {
    db: &'a Database,
}

impl<'a> MonthOverrideService<'a> {
    pub fn new(db: &'a Database) -> MonthOverrideService<'a> {
        MonthOverrideService { db }
    }

    /// Newest month first.
    pub fn list(&self) -> Result<Vec<MonthOverrideView>, AppError> {
        Ok(MonthOverrideRepo::new(self.db)
            .list()?
            .into_iter()
            .rev()
            .map(|(month, hours)| MonthOverrideView {
                year_month: month.to_string(),
                hours,
            })
            .collect())
    }

    /// Upserts the month, then returns the new list.
    pub fn set(&self, year_month: &str, hours: &str) -> Result<Vec<MonthOverrideView>, AppError> {
        let month = Self::month(year_month)?;
        let hours = InputRules::whole_number(hours, MIN_OVERRIDE_HOURS..=MAX_REQUIRED_HOURS)
            .ok_or_else(|| AppError::InvalidInput(SettingsMessages::override_hours_range()))?;
        MonthOverrideRepo::new(self.db).set(month, hours)?;
        self.list()
    }

    pub fn remove(&self, year_month: &str) -> Result<Vec<MonthOverrideView>, AppError> {
        MonthOverrideRepo::new(self.db).remove(Self::month(year_month)?)?;
        self.list()
    }

    fn month(text: &str) -> Result<YearMonth, AppError> {
        text.parse()
            .map_err(|_| AppError::InvalidInput(PICK_A_MONTH.to_string()))
    }
}
