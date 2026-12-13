use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum BillableChoice {
    Any,
    Yes,
    No,
}

/// The filters as the UI sends them; `None` means every project or tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ReportFilterInput {
    pub project_id: Option<i64>,
    pub tag_id: Option<i64>,
    pub billable: BillableChoice,
}
