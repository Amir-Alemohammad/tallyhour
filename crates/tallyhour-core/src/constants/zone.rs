/// Separates the region from the city in an IANA name such as `Asia/Tehran`.
pub const ZONE_REGION_SEPARATOR: char = '/';
/// Legacy fixed-offset names (`Etc/GMT+3`) are left out of the zone list.
pub const ZONE_EXCLUDED_PREFIX: &str = "Etc/";
/// The one bare name the zone list keeps.
pub const UTC_ZONE_NAME: &str = "UTC";
