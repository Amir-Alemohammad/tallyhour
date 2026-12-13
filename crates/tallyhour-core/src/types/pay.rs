use rust_decimal::Decimal;

use crate::types::{Currency, PayMode, Ratio};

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

/// The exact figures every pay amount of a period derives from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayBasis {
    pub required_minutes: Ratio,
    pub salary: Ratio,
    pub minute_rate: Ratio,
}

/// The gap between worked and required time as the statement shows it.
/// `minutes` is the absolute rounded value; `extra` follows the rounded
/// minutes, so a sub-minute shortfall reads as extra, never "−0:00".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PayDifference {
    pub extra: bool,
    pub minutes: i64,
}
