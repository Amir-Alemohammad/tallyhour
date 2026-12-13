use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{DurationKpi, MoneyKpi, RequiredNote, StatusTone};

/// The four tiles above a report, formatted for display.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReportKpis {
    pub worked: DurationKpi,
    pub worked_note: String,
    pub progress_percent: u32,
    pub met: bool,
    pub required: DurationKpi,
    pub required_note: RequiredNote,
    pub difference_label: String,
    pub difference: DurationKpi,
    pub difference_tone: StatusTone,
    pub difference_note: String,
    pub salary: MoneyKpi,
    pub salary_note: String,
}
