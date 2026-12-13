use crate::constants::{
    OVERTIME_LABEL_UNPAID, OVERTIME_LABEL_X1, OVERTIME_LABEL_X1_25, OVERTIME_LABEL_X1_5,
    OVERTIME_LABEL_X2, PAY_LABEL_HOURLY, PAY_LABEL_MONTHLY_DEDUCT, PAY_LABEL_MONTHLY_FIXED,
};
use crate::types::{Overtime, PayMode};

/// Statement line labels shared by the settings preview and the exports.
pub struct PayLabels;

impl PayLabels {
    pub fn regular(mode: PayMode, deduct_missing: bool) -> &'static str {
        match (mode, deduct_missing) {
            (PayMode::Monthly, true) => PAY_LABEL_MONTHLY_DEDUCT,
            (PayMode::Monthly, false) => PAY_LABEL_MONTHLY_FIXED,
            (PayMode::Hourly, _) => PAY_LABEL_HOURLY,
        }
    }

    pub fn overtime_factor(overtime: Overtime) -> &'static str {
        match overtime {
            Overtime::X1 => OVERTIME_LABEL_X1,
            Overtime::X1_25 => OVERTIME_LABEL_X1_25,
            Overtime::X1_5 => OVERTIME_LABEL_X1_5,
            Overtime::X2 => OVERTIME_LABEL_X2,
            Overtime::Unpaid => OVERTIME_LABEL_UNPAID,
        }
    }
}
