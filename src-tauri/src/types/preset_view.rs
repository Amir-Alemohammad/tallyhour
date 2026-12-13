use serde::{Deserialize, Serialize};
use tallyhour_core::types::PresetKind;
use ts_rs::TS;

use super::PeriodView;

/// One quick period in the picker, resolved against today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PresetView {
    pub kind: PresetKind,
    pub label: String,
    pub period: PeriodView,
}
