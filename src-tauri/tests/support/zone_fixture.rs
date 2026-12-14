use chrono::NaiveDate;
use tallyhour_core::types::Settings;
use tallyhour_core::zone::{AppZone, LocalZone, NamedZone};
use tallyhour_lib::app::LiveZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use super::{migrated, utc};

/// Builds databases and live zones for the time zone tests.
pub struct ZoneFixture;

impl ZoneFixture {
    pub fn tehran() -> AppZone {
        AppZone::Named(NamedZone::parse("Asia/Tehran").unwrap())
    }

    /// A live zone on `Asia/Tehran`.
    pub fn tehran_live() -> LiveZone {
        LiveZone::new(Self::tehran())
    }

    /// The calendar date `utc_ms` falls on in `zone`.
    pub fn local_date(zone: &dyn LocalZone, utc_ms: i64) -> NaiveDate {
        zone.local(utc_ms).date()
    }

    /// A live zone fixed on UTC, the zone the import and restore tests read in.
    pub fn utc() -> LiveZone {
        LiveZone::new(AppZone::Named(NamedZone::parse("UTC").unwrap()))
    }

    /// A migrated database whose saved settings hold `time_zone`.
    pub fn database_with(time_zone: Option<&str>) -> Database {
        let db = migrated();
        let settings = Settings {
            time_zone: time_zone.map(str::to_string),
            ..Default::default()
        };
        SettingsRepo::new(&db).save(&settings).unwrap();
        db
    }

    /// A live zone loaded from settings that hold `time_zone`.
    pub fn live(time_zone: Option<&str>) -> LiveZone {
        LiveZone::load(&Self::database_with(time_zone))
    }

    /// A fixed instant used as the clock in the time zone tests.
    pub fn now() -> i64 {
        utc(2026, 12, 14, 12, 0)
    }

    /// The time zone saved in the settings of `db`.
    pub fn saved(db: &Database) -> Option<String> {
        SettingsRepo::new(db).load().unwrap().time_zone
    }
}
