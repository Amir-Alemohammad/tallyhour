use chrono_tz::TZ_VARIANTS;

use crate::constants::{UTC_ZONE_NAME, ZONE_EXCLUDED_PREFIX, ZONE_REGION_SEPARATOR};
use crate::types::ZoneOption;
use crate::zone::{NamedZone, OffsetLabel};

/// The IANA zones the picker offers.
pub struct ZoneCatalog;

impl ZoneCatalog {
    /// Region/city names without `Etc/`, plus `UTC`, sorted.
    pub fn names() -> Vec<&'static str> {
        let mut names: Vec<&'static str> = TZ_VARIANTS
            .iter()
            .map(|tz| tz.name())
            .filter(|name| Self::is_offered(name))
            .collect();
        names.sort_unstable();
        names
    }

    /// Each name with its offset at `utc_ms`, e.g. `Asia/Tehran (UTC+03:30)`.
    pub fn options(utc_ms: i64) -> Vec<ZoneOption> {
        Self::names()
            .into_iter()
            .filter_map(|name| Self::option(name, utc_ms))
            .collect()
    }

    fn option(name: &str, utc_ms: i64) -> Option<ZoneOption> {
        let zone = NamedZone::parse(name)?;
        Some(ZoneOption {
            name: name.to_string(),
            label: format!("{name} ({})", OffsetLabel::at(&zone, utc_ms)),
        })
    }

    fn is_offered(name: &str) -> bool {
        name == UTC_ZONE_NAME
            || (name.contains(ZONE_REGION_SEPARATOR) && !name.starts_with(ZONE_EXCLUDED_PREFIX))
    }
}
