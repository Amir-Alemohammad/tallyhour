use chrono::NaiveDate;
use tallyhour_core::types::Settings;
use tallyhour_core::zone::{AppZone, LocalZone, NamedZone};
use tallyhour_lib::app::LiveZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use super::migrated;

/// Builds databases and live zones for the time zone tests.
pub struct ZoneFixture;

impl ZoneFixture {
    pub fn tehran() -> AppZone {
        AppZone::Named(NamedZone::parse("Asia/Tehran").unwrap())
    }

    /// The calendar date `utc_ms` falls on in `zone`.
    pub fn local_date(zone: &dyn LocalZone, utc_ms: i64) -> NaiveDate {
        zone.local(utc_ms).date()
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
}
