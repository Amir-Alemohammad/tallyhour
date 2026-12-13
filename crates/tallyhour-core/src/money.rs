use rust_decimal::{Decimal, RoundingStrategy};

use crate::constants::THOUSANDS_GROUP;
use crate::types::Currency;

pub struct MoneyFormat;

impl MoneyFormat {
    /// Rounds half away from zero to the currency's decimals.
    pub fn round(amount: Decimal, currency: Currency) -> Decimal {
        amount.round_dp_with_strategy(currency.decimals(), RoundingStrategy::MidpointAwayFromZero)
    }

    pub fn format(amount: Decimal, currency: Currency) -> String {
        let rounded = Self::round(amount, currency);
        let sign = if rounded.is_sign_negative() && !rounded.is_zero() {
            "-"
        } else {
            ""
        };
        let digits = format!("{:.*}", currency.decimals() as usize, rounded.abs());
        let (int_part, frac_part) = match digits.split_once('.') {
            Some((int_part, frac)) => (int_part, Some(frac)),
            None => (digits.as_str(), None),
        };
        let number = match frac_part {
            Some(frac) => format!("{}.{frac}", Self::group_thousands(int_part)),
            None => Self::group_thousands(int_part),
        };
        match currency {
            Currency::Usd => format!("{sign}${number}"),
            Currency::Eur => format!("{sign}€{number}"),
            Currency::Irt => format!("{sign}{number} IRT"),
        }
    }

    fn group_thousands(int_digits: &str) -> String {
        let len = int_digits.len();
        let mut grouped = String::with_capacity(len + len / THOUSANDS_GROUP);
        for (i, ch) in int_digits.chars().enumerate() {
            if i > 0 && (len - i).is_multiple_of(THOUSANDS_GROUP) {
                grouped.push(',');
            }
            grouped.push(ch);
        }
        grouped
    }
}
