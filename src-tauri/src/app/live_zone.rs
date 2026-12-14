use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use chrono::NaiveDateTime;
use tallyhour_core::zone::{AppZone, LocalZone, ZoneLabel};
use tallyhour_store::database::Database;
use tallyhour_store::repos::settings::SettingsRepo;

use crate::constants::{FALLBACK_ZONE_NAME, ZONE_LOAD_FAILED};
use crate::types::ZoneSnapshot;

/// The one time zone the whole app works in, shared by the commands, the tray and the tracking
/// runner. A change made in settings is seen by every clone at once.
#[derive(Clone)]
pub struct LiveZone {
    zone: Arc<RwLock<AppZone>>,
}

impl LiveZone {
    pub fn new(zone: AppZone) -> LiveZone {
        LiveZone {
            zone: Arc::new(RwLock::new(zone)),
        }
    }

    /// The zone saved in the settings; the system zone when they cannot be read.
    pub fn load(db: &Database) -> LiveZone {
        let setting = SettingsRepo::new(db)
            .load()
            .inspect_err(|error| eprintln!("{ZONE_LOAD_FAILED}{error}"))
            .ok()
            .and_then(|settings| settings.time_zone);
        LiveZone::new(AppZone::from_setting(setting.as_deref()))
    }

    pub fn set(&self, zone: AppZone) {
        self.update(|current| *current = zone);
    }

    /// Changes the zone in place under the write lock.
    pub fn update(&self, change: impl FnOnce(&mut AppZone)) {
        change(&mut self.write());
    }

    /// The zone name with its offset at `utc_ms`, such as `Asia/Tehran (UTC+03:30)`.
    pub fn label_at(&self, utc_ms: i64) -> String {
        let zone = self.read();
        ZoneLabel::at(&Self::name_of(&zone), &*zone, utc_ms)
    }

    /// The name, label and system flag at `utc_ms`, read under one lock so they always agree.
    pub fn snapshot_at(&self, utc_ms: i64) -> ZoneSnapshot {
        let zone = self.read();
        let name = Self::name_of(&zone);
        ZoneSnapshot {
            label: ZoneLabel::at(&name, &*zone, utc_ms),
            name,
            is_system: zone.is_system(),
        }
    }

    pub fn is_system(&self) -> bool {
        self.read().is_system()
    }

    /// The IANA name of the zone in use; the computer's own name for the system zone.
    pub fn name(&self) -> String {
        Self::name_of(&self.read())
    }

    fn name_of(zone: &AppZone) -> String {
        if zone.is_system() {
            return zone.name(&Self::system_name());
        }
        zone.name("")
    }

    /// The computer's own IANA zone name, `UTC` when that cannot be read.
    pub fn system_name() -> String {
        iana_time_zone::get_timezone().unwrap_or_else(|_| FALLBACK_ZONE_NAME.to_string())
    }

    /// A lock poisoned by a panic in another call is taken over: the zone is a plain value, so
    /// it is never left half-written.
    fn read(&self) -> RwLockReadGuard<'_, AppZone> {
        self.zone.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write(&self) -> RwLockWriteGuard<'_, AppZone> {
        self.zone.write().unwrap_or_else(PoisonError::into_inner)
    }
}

impl LocalZone for LiveZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        self.read().local(utc_ms)
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        self.read().utc_ms(local)
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        self.read().is_ambiguous(local)
    }
}
