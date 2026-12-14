use chrono::{NaiveDateTime, TimeZone};
use chrono_tz::Tz;

use crate::utc_instant::UtcInstant;
use crate::zone::{EarliestInstant, LocalZone};

/// An IANA time zone such as `Asia/Tehran`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NamedZone {
    tz: Tz,
}

impl NamedZone {
    /// `None` for a name the bundled tz database does not know.
    pub fn parse(name: &str) -> Option<NamedZone> {
        name.parse::<Tz>().ok().map(|tz| NamedZone { tz })
    }

    pub fn name(&self) -> &str {
        self.tz.name()
    }
}

impl LocalZone for NamedZone {
    fn local(&self, utc_ms: i64) -> NaiveDateTime {
        UtcInstant::from_ms(utc_ms)
            .with_timezone(&self.tz)
            .naive_local()
    }

    fn utc_ms(&self, local: NaiveDateTime) -> Option<i64> {
        EarliestInstant::ms(self.tz.from_local_datetime(&local))
    }

    fn is_ambiguous(&self, local: NaiveDateTime) -> bool {
        EarliestInstant::is_ambiguous(&self.tz.from_local_datetime(&local))
    }
}
