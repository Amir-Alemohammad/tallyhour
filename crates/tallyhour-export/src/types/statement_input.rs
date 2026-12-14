use tallyhour_core::types::report::Report;
use tallyhour_core::types::Settings;

use super::{AppliedFilters, ExportOptions, ReportKind};

/// Everything a document is built from. Employee and manager come from the settings.
#[derive(Debug, Clone)]
pub struct StatementInput<'a> {
    pub report: &'a Report,
    pub settings: &'a Settings,
    pub kind: ReportKind,
    pub options: ExportOptions,
    pub filters: AppliedFilters,
    pub required_note: String,
    /// The work zone with its offset at the period start, such as `Asia/Tehran (UTC+03:30)`.
    pub zone_label: String,
    /// The bare IANA name of the work zone, such as `Asia/Tehran`.
    pub zone_name: String,
}
