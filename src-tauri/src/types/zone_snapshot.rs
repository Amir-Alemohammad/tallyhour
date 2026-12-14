/// The live zone's name, label and system flag, read together at one instant.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneSnapshot {
    pub name: String,
    /// `<name> (UTC±HH:MM)`.
    pub label: String,
    pub is_system: bool,
}
