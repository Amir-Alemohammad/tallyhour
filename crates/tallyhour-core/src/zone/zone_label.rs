use crate::zone::{LocalZone, OffsetLabel};

/// A zone's name with its offset at one instant, such as `Asia/Tehran (UTC+03:30)`.
pub struct ZoneLabel;

impl ZoneLabel {
    pub fn at(name: &str, zone: &dyn LocalZone, utc_ms: i64) -> String {
        format!("{name} ({})", OffsetLabel::at(zone, utc_ms))
    }
}
