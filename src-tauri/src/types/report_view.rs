use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{ChartView, DetailPage, FilterOptions, GroupView, PeriodView, ReportKpis, WeeklyView};

/// Everything the Reports screen shows for one query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReportView {
    pub period: PeriodView,
    pub entry_count: u32,
    pub empty: bool,
    pub kpis: ReportKpis,
    pub hourly_rate: String,
    pub chart: ChartView,
    pub groups: Vec<GroupView>,
    pub total_hours: String,
    pub total_value: String,
    pub detail: DetailPage,
    pub weekly: WeeklyView,
    pub options: FilterOptions,
}
