use chrono::{NaiveDate, NaiveTime};
use rust_decimal::Decimal;
use tallyhour_core::types::Currency;

/// One typed table value; writers decide how each kind is shown or stored.
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Minutes(i64),
    SignedMinutes(i64),
    DecimalHours(i64),
    Share(Decimal),
    Money(Decimal, Currency),
    Count(u32),
    Date(NaiveDate),
    Time(NaiveTime),
    Bool(bool),
}
