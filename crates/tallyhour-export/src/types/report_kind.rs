use serde::{Deserialize, Serialize};

use crate::constants::{
    SLUG_DETAILED, SLUG_SALARY, SLUG_SUMMARY, SLUG_WEEKLY, TITLE_DETAILED, TITLE_SALARY,
    TITLE_SUMMARY, TITLE_WEEKLY,
};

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
            ReportKind::Salary => SLUG_SALARY,
            ReportKind::Summary => SLUG_SUMMARY,
            ReportKind::Detailed => SLUG_DETAILED,
            ReportKind::Weekly => SLUG_WEEKLY,
        }
    }

    pub fn title(&self) -> &'static str {
        match self {
            ReportKind::Salary => TITLE_SALARY,
            ReportKind::Summary => TITLE_SUMMARY,
            ReportKind::Detailed => TITLE_DETAILED,
            ReportKind::Weekly => TITLE_WEEKLY,
        }
    }
}
