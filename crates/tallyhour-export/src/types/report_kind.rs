use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "lowercase")]
pub enum ReportKind {
    Salary,
    Summary,
    Detailed,
    Weekly,
}

impl ReportKind {
    /// The `<report>` part of the export file name.
    pub fn slug(&self) -> &'static str {
        match self {
            ReportKind::Salary => "salary-statement",
            ReportKind::Summary => "summary",
            ReportKind::Detailed => "detailed",
            ReportKind::Weekly => "weekly",
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            ReportKind::Salary => "Salary statement",
            ReportKind::Summary => "Summary report",
            ReportKind::Detailed => "Detailed report",
            ReportKind::Weekly => "Weekly report",
        }
    }
}
