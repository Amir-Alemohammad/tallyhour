use tallyhour_core::types::ThemeChoice;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use crate::errors::AppError;

/// Reads and stores the theme choice in the settings.
pub struct ThemeService<'a> {
    db: &'a Database,
}

impl<'a> ThemeService<'a> {
    pub fn new(db: &'a Database) -> ThemeService<'a> {
        ThemeService { db }
    }

    pub fn theme(&self) -> Result<ThemeChoice, AppError> {
        Ok(SettingsRepo::new(self.db).load()?.theme)
    }

    /// Changes only the theme; the other settings stay as stored.
    pub fn set_theme(&self, theme: ThemeChoice) -> Result<ThemeChoice, AppError> {
        let repo = SettingsRepo::new(self.db);
        let mut settings = repo.load()?;
        settings.theme = theme;
        repo.save(&settings)?;
        Ok(theme)
    }
}
