use tallyhour_core::zone::LocalZone;
use tallyhour_store::clock::Clock;

use crate::types::Now;

impl Now {
    pub fn at(utc_ms: i64, zone: &dyn LocalZone) -> Now {
        Now {
            utc_ms,
            today: zone.local(utc_ms).date(),
        }
    }

    /// The store clock read in `zone`.
    pub fn current(zone: &dyn LocalZone) -> Now {
        Now::at(Clock::now_ms(), zone)
    }
}
