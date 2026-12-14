use chrono::NaiveDateTime;

use crate::zone::{LocalZone, NamedZone, SystemZone};

/// The zone the app works in: the computer's, or a chosen IANA zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppZone {
    System(SystemZone),
    Named(NamedZone),
}

impl AppZone {
    /// `None` and any unknown name give the system zone.
    pub fn from_setting(time_zone: Option<&str>) -> AppZone {
        time_zone
            .and_then(NamedZone::parse)
            .map_or(AppZone::System(SystemZone), AppZone::Named)
    }

    /// The IANA name of a named zone, or `system_name` for the system zone.
    pub fn name(&self, system_name: &str) -> String {
        match self {
            AppZone::System(_) => system_name.to_string(),
            AppZone::Named(zone) => zone.name().to_string(),
        }
    }

    pub fn is_system(&self) -> bool {
        matches!(self, AppZone::System(_))
    }

    fn inner(&self) -> &dyn LocalZone {
        match self {
            AppZone::System(zone) => zone,
            AppZone::Named(zone) => zone,
        }
    }
}

impl LocalZone for AppZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        self.inner().local(utc_ms)
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        self.inner().utc_ms(local)
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        self.inner().is_ambiguous(local)
    }
}
