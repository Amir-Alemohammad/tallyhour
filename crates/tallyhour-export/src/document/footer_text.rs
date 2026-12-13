use tallyhour_core::money::MoneyFormat;

use crate::constants::{FOOTER_BRAND, FOOTER_RATE, FOOTER_SEPARATOR};
use crate::rounding_text::RoundingText;
use crate::types::StatementInput;

pub struct FooterText;

impl FooterText {
    /// `Made with Tallyhour · rate $17.93/h · exact times`.
    pub fn of(input: &StatementInput) -> String {
        let pay = &input.report.pay;
        let rate = MoneyFormat::format(pay.hourly_rate, pay.currency);
        let rounding = RoundingText::footer(input.settings.rounding);
        [
            FOOTER_BRAND.to_string(),
            format!("{FOOTER_RATE} {rate}/h"),
            rounding,
        ]
        .join(FOOTER_SEPARATOR)
    }
}
