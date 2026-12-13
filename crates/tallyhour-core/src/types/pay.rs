use rust_decimal::Decimal;

use crate::types::{Currency, PayMode};

/// One settled pay statement. Money fields are rounded to the currency;
/// minute fields stay exact.
#[derive(Debug, Clone, PartialEq)]
pub struct PayBreakdown {
    pub mode: PayMode,
    pub currency: Currency,
    pub worked_minutes: i64,
    pub required_minutes: Decimal,
    pub difference_minutes: Decimal,
    pub hourly_rate: Decimal,
    pub regular_pay: Decimal,
    pub overtime_minutes: Decimal,
    pub overtime_factor: Decimal,
    pub overtime_pay: Decimal,
    pub total: Decimal,
}
