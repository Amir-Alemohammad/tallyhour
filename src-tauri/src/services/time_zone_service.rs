use tallyhour_core::types::ZoneOption;
use tallyhour_core::zone::{AppZone, NamedZone, ZoneCatalog};
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use crate::app::LiveZone;
use crate::constants::{SYSTEM_ZONE_LABEL, UNKNOWN_TIME_ZONE};
use crate::errors::AppError;
use crate::types::ZoneView;

/// Reads and changes the work time zone: the saved setting and the live zone together.
/// Callers hold the database lock first; the zone is only touched after the save.
pub struct TimeZoneService<'a> {
    db: &'a Database,
    live: &'a LiveZone,
}

impl<'a> TimeZoneService<'a> {
    pub fn new(db: &'a Database, live: &'a LiveZone) -> TimeZoneService<'a> {
        TimeZoneService { db, live }
    }

    pub fn current(&self, now_ms: i64) -> Result<ZoneView, AppError> {
        let settings = SettingsRepo::new(self.db).load()?;
        Ok(self.view(settings.time_zone, now_ms))
    }

    /// The System choice first, then every catalog zone with its offset at `now_ms`.
    pub fn options(&self, now_ms: i64) -> Vec<ZoneOption> {
        let system_name = LiveZone::system_name();
        let mut options = vec![ZoneOption {
            label: format!("{SYSTEM_ZONE_LABEL} ({system_name})"),
            name: system_name,
        }];
        options.extend(ZoneCatalog::options(now_ms));
        options
    }

    /// `None` chooses the system zone. An unknown name is refused and changes nothing.
    pub fn set(&self, choice: Option<String>, now_ms: i64) -> Result<ZoneView, AppError> {
        let zone = Self::parse(choice.as_deref())?;
        let repo = SettingsRepo::new(self.db);
        let mut settings = repo.load()?;
        settings.time_zone = choice.clone();
        repo.save(&settings)?;
        self.live.set(zone);
        Ok(self.view(choice, now_ms))
    }

    fn parse(choice: Option<&str>) -> Result<AppZone, AppError> {
        match choice {
            None => Ok(AppZone::from_setting(None)),
            Some(name) => NamedZone::parse(name)
                .map(AppZone::Named)
                .ok_or_else(|| AppError::InvalidInput(format!("{UNKNOWN_TIME_ZONE}{name}"))),
        }
    }

    /// The effective choice is shown: a saved name that fell back to the system zone is `None`.
    fn view(&self, choice: Option<String>, now_ms: i64) -> ZoneView {
        let zone = self.live.snapshot_at(now_ms);
        ZoneView {
            choice: choice.filter(|_| !zone.is_system),
            label: zone.label,
            name: zone.name,
            is_system: zone.is_system,
        }
    }
}
