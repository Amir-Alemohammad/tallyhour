use tallyhour_core::zone::{LocalZone, SystemZone};
use tallyhour_store::clock::Clock;

use crate::types::Now;

impl Now {
    pub fn at(utc_ms: i64, zone: &dyn LocalZone) -> Now {
        Now {
            utc_ms,
            today: zone.local(utc_ms).date(),
        }
    }

    /// The store clock read in the system time zone.
    pub fn system() -> Now {
        Now::at(Clock::now_ms(), &SystemZone)
    }
}
