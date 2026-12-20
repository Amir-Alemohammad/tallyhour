use rust_decimal::Decimal;

use crate::constants::{LABEL_EXTRA_HOURS, LABEL_MISSING_HOURS, SIGN_EXTRA, SIGN_MISSING};
use crate::duration::DurationFormat;
use crate::number_text::NumberText;
use crate::types::pay::{PayBreakdown, PayDifference};

impl PayDifference {
    pub fn of_minutes(difference: Decimal) -> PayDifference {
        let rounded = NumberText::whole_minutes(difference);
        PayDifference {
            extra: rounded >= 0,
            minutes: rounded.abs(),
        }
    }

    pub fn of(pay: &PayBreakdown) -> PayDifference {
        Self::of_minutes(pay.difference_minutes)
    }

    pub fn label(&self) -> &'static str {
        if self.extra {
            LABEL_EXTRA_HOURS
        } else {
            LABEL_MISSING_HOURS
        }
    }

    pub fn sign(&self) -> &'static str {
        if self.extra {
            SIGN_EXTRA
        } else {
            SIGN_MISSING
        }
    }

    /// The minutes with their sign: negative when hours are missing.
    pub fn signed_minutes(&self) -> i64 {
        if self.extra {
            self.minutes
        } else {
            -self.minutes
        }
    }

    /// `+5:45` or `−0:45`.
    pub fn signed_hm(&self) -> String {
        format!("{}{}", self.sign(), DurationFormat::hm(self.minutes))
    }

    /// `+5h 45m` or `−0h 45m`.
    pub fn signed_hours_minutes(&self) -> String {
        format!(
            "{}{}",
            self.sign(),
            DurationFormat::hours_minutes(self.minutes)
        )
    }
}
