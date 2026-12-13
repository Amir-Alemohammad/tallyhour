use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A duration tile value: `sign`, grouped `hours`, and `minutes` unless they are `00`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct DurationKpi {
    pub sign: String,
    pub hours: String,
    pub minutes: Option<String>,
}

/// A money tile value split around the amount, so the UI can style the symbol.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct MoneyKpi {
    pub prefix: String,
    pub amount: String,
    pub suffix: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
#[serde(rename_all = "lowercase")]
pub enum StatusTone {
    Ok,
    Warn,
    Danger,
}
