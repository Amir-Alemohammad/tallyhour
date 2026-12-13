use crate::types::{ExportOptionKey, ExportOptions, ReportKind, SectionSet};

/// Decides which sections a report kind contains; each kind locks its own on.
pub struct SectionPlan;

impl SectionPlan {
    pub fn sections(kind: ReportKind, options: &ExportOptions) -> SectionSet {
        let locked = Self::locked(kind);
        let on = |key: ExportOptionKey, chosen: bool| chosen || locked == Some(key);
        SectionSet {
            statement: on(ExportOptionKey::Salary, options.salary),
            groups: on(ExportOptionKey::Groups, options.groups),
            weekly: kind == ReportKind::Weekly,
            entries: on(ExportOptionKey::Entries, options.entries),
            signature: options.signature,
        }
    }

    /// The option the kind forces on; `None` for the weekly report.
    pub fn locked(kind: ReportKind) -> Option<ExportOptionKey> {
        match kind {
            ReportKind::Salary => Some(ExportOptionKey::Salary),
            ReportKind::Summary => Some(ExportOptionKey::Groups),
            ReportKind::Detailed => Some(ExportOptionKey::Entries),
            ReportKind::Weekly => None,
        }
    }
}
