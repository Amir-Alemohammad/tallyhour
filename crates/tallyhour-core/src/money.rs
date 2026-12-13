use rust_decimal::{Decimal, RoundingStrategy};

use crate::constants::THOUSANDS_GROUP;
use crate::types::Currency;

pub struct MoneyFormat;

impl MoneyFormat {
    /// Rounds half away from zero to the currency's decimals.
    pub fn round(amount: Decimal, currency: Currency) -> Decimal {
        amount.round_dp_with_strategy(currency.decimals(), RoundingStrategy::MidpointAwayFromZero)
    }

    /// Rounded, fixed decimals, no grouping and no symbol: `2600.00`.
    pub fn plain(amount: Decimal, currency: Currency) -> String {
        format!(
            "{:.*}",
            currency.decimals() as usize,
            Self::round(amount, currency)
        )
    }

    /// Rounded, grouped, signed digits without the currency symbol.
    pub fn number(amount: Decimal, currency: Currency) -> String {
        let rounded = Self::round(amount, currency);
        let sign = if rounded.is_sign_negative() && !rounded.is_zero() {
            "-"
        } else {
            ""
        };
        let digits = Self::plain(rounded.abs(), currency);
        match digits.split_once('.') {
            Some((int_part, frac)) => format!("{sign}{}.{frac}", Self::group_thousands(int_part)),
            None => format!("{sign}{}", Self::group_thousands(&digits)),
        }
    }

    pub fn format(amount: Decimal, currency: Currency) -> String {
        let number = Self::number(amount, currency);
        let symbol = currency.symbol();
        if currency.symbol_after() {
            return format!("{number} {symbol}");
        }
        match number.strip_prefix('-') {
            Some(unsigned) => format!("-{symbol}{unsigned}"),
            None => format!("{symbol}{number}"),
        }
    }

    pub fn group_thousands(int_digits: &str) -> String {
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
