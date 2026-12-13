use rusqlite::OptionalExtension;
use tallyhour_core::types::Settings;

use crate::constants::SETTINGS_KEY_APP;
use crate::database::Database;
use crate::error::StoreError;

pub struct SettingsRepo<'a> {
    db: &'a Database,
}

impl<'a> SettingsRepo<'a> {
    pub fn new(db: &'a Database) -> Self {
        SettingsRepo { db }
    }

    /// Returns the stored settings, or the defaults when nothing was saved yet.
    pub fn load(&self) -> Result<Settings, StoreError> {
        let json: Option<String> = self
            .db
            .conn()
            .query_row(
                "SELECT value FROM settings WHERE key = ?1",
                [SETTINGS_KEY_APP],
                |row| row.get(0),
            )
            .optional()?;
        match json {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(Settings::default()),
        }
    }

    /// Validates, then upserts the settings as one JSON blob.
    pub fn save(&self, settings: &Settings) -> Result<(), StoreError> {
        settings.validate()?;
        let json = serde_json::to_string(settings)?;
        self.db.conn().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            (SETTINGS_KEY_APP, json),
        )?;
        Ok(())
    }
}
