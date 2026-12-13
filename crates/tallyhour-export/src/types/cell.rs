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
    /// An end time with the number of days after the start date it falls on.
    EndTime(NaiveTime, u32),
    Bool(bool),
}
