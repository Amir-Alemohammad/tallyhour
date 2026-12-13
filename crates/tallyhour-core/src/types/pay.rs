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

/// Pay per minute as an exact fraction `numerator / denominator`, so that
/// division happens once, last, and half-cent results are never cut short.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PayBasis {
    pub numerator: Decimal,
    pub denominator: Decimal,
}

impl PayBasis {
    pub fn amount_for(&self, minutes: Decimal) -> Decimal {
        if self.denominator.is_zero() {
            return Decimal::ZERO;
        }
        self.numerator * minutes / self.denominator
    }

    pub fn hourly_rate(&self, minutes_per_hour: Decimal) -> Decimal {
        self.amount_for(minutes_per_hour)
    }
}
