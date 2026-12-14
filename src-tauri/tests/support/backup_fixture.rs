use std::path::{Path, PathBuf};

use tallyhour_core::types::Settings;
use tallyhour_lib::app::AppState;
use tallyhour_lib::types::{PickedFile, StagedBackup};
use tallyhour_store::backup::json::BackupJson;
use tallyhour_store::backup::restorer::Restorer;
use tallyhour_store::constants::SETTINGS_KEY_APP;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::types::backup::BackupSetting;

use super::TempDir;

/// The checked-in backups (the rich one shared with the store's tests) and the backup test
/// helpers.
pub struct BackupFixture;

impl BackupFixture {
    /// Projects `Platform API` and archived `Old`, tags `backend` and `team`, a finished entry
    /// on 2026-11-02 and an entry running since 2026-12-13 09:00 UTC, default settings and an
    /// override for 2026-12; made 2026-12-13 10:15 UTC.
    pub const RICH: &'static [u8] =
        include_bytes!("../../../crates/tallyhour-store/tests/fixtures/rich_backup.json");
    /// A fresh database's backup: no rows at all; made 2026-12-13 10:15 UTC.
    pub const EMPTY: &'static [u8] = include_bytes!("../fixtures/empty_backup.json");

    /// Replaces everything in `db` with the rich backup's rows.
    pub fn rich(db: &Database) {
        Restorer::new(db)
            .replace_all(&BackupJson::parse(Self::RICH).unwrap())
            .unwrap();
    }

    /// Replaces everything behind the app's lock with the rich backup's rows.
    pub fn rich_state(state: &AppState) {
        state
            .with_db(|db| {
                Self::rich(db);
                Ok(())
            })
            .unwrap();
    }

    /// A migrated database file at `dir/tallyhour.db` holding the rich rows, with its path.
    pub fn rich_store(dir: &TempDir) -> (Database, PathBuf) {
        let path = dir.path().join("tallyhour.db");
        let mut db = Database::open(&path).unwrap();
        db.migrate().unwrap();
        Self::rich(&db);
        (db, path)
    }

    /// `bytes` as a picked `name`.
    pub fn file(name: &str, bytes: &[u8]) -> PickedFile {
        PickedFile {
            name: name.into(),
            bytes: bytes.to_vec(),
        }
    }

    /// The empty backup, staged as the restore pick stages it.
    pub fn staged_empty() -> StagedBackup {
        StagedBackup {
            file_name: "empty.json".into(),
            doc: BackupJson::parse(Self::EMPTY).unwrap(),
        }
    }

    /// The rich backup, staged, with one project color broken so the restore refuses it.
    pub fn staged_damaged() -> StagedBackup {
        let mut doc = BackupJson::parse(Self::RICH).unwrap();
        doc.projects[0].color = "red".into();
        StagedBackup {
            file_name: "damaged.json".into(),
            doc,
        }
    }

    /// The empty backup with its saved work zone set to the raw `time_zone` text.
    pub fn staged_with_zone(time_zone: &str) -> StagedBackup {
        let mut staged = Self::staged_empty();
        let settings = Settings {
            time_zone: Some(time_zone.to_string()),
            ..Settings::default()
        };
        staged.doc.settings.push(BackupSetting {
            key: SETTINGS_KEY_APP.to_string(),
            value: serde_json::to_string(&settings).unwrap(),
        });
        staged
    }

    /// Saves `time_zone` in the settings behind the app's lock.
    pub fn save_zone(state: &AppState, time_zone: Option<&str>) {
        state
            .with_db(|db| {
                let repo = SettingsRepo::new(db);
                let mut settings = repo.load()?;
                settings.time_zone = time_zone.map(str::to_string);
                repo.save(&settings)?;
                Ok(())
            })
            .unwrap();
    }

    /// The time zone saved in the settings behind the app's lock.
    pub fn saved_zone(state: &AppState) -> Option<String> {
        state
            .with_db(|db| Ok(SettingsRepo::new(db).load()?.time_zone))
            .unwrap()
    }

    /// The damaged backup's bytes, as a picked file would hold them.
    pub fn damaged_bytes() -> Vec<u8> {
        BackupJson::to_bytes(&Self::staged_damaged().doc).unwrap()
    }

    /// The names of the files in the folder holding `path`, sorted.
    pub fn files_beside(path: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    /// `bytes` written to `backup.json` in `dir`, as the open dialog would pick it.
    pub fn on_disk(dir: &TempDir, bytes: &[u8]) -> PathBuf {
        let path = dir.path().join("backup.json");
        std::fs::write(&path, bytes).unwrap();
        path
    }
}
