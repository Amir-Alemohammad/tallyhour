use serde::{Deserialize, Serialize};
use tallyhour_core::types::report::GroupBy;
use ts_rs::TS;

use super::{PeriodInput, ReportFilterInput};

/// One request for a report: the period, the filters, the grouping and how many detail rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReportQuery {
    pub period: PeriodInput,
    pub filter: ReportFilterInput,
    pub group_by: GroupBy,
    pub detail_limit: u32,
}
