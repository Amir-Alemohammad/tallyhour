use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use super::SettingsFormParser;
use crate::errors::AppError;
use crate::types::{FieldError, SettingsForm, SettingsSaveResult};
use crate::views::SettingsFormMapper;

/// Shows and saves the settings form; a refused form writes nothing.
pub struct SettingsService<'a> {
    db: &'a Database,
}

impl<'a> SettingsService<'a> {
    pub fn new(db: &'a Database) -> SettingsService<'a> {
        SettingsService { db }
    }

    pub fn form(&self) -> Result<SettingsForm, AppError> {
        Ok(SettingsFormMapper::form(
            &SettingsRepo::new(self.db).load()?,
        ))
    }

    /// Stores the form on top of the stored settings (the theme stays). On a refusal the
    /// result carries the stored form and the field error.
    pub fn save(&self, form: &SettingsForm) -> Result<SettingsSaveResult, AppError> {
        let repo = SettingsRepo::new(self.db);
        let stored = repo.load()?;
        match SettingsFormParser::apply(form, &stored) {
            Ok(settings) => {
                repo.save(&settings)?;
                Ok(SettingsSaveResult {
                    form: SettingsFormMapper::form(&settings),
                    error: None,
                })
            }
            Err(issue) => Ok(SettingsSaveResult {
                form: SettingsFormMapper::form(&stored),
                error: Some(FieldError::from(issue)),
            }),
        }
    }
}
