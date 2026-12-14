use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Serialize;
use tallyhour_core::types::report::GroupBy;
use tallyhour_core::types::{Currency, Overtime, PayMode, Rounding};

/// The JSON file, schema 1. Field order is the key order of the file.
#[derive(Debug, Serialize)]
pub struct JsonExport<'a> {
    pub schema: u32,
    pub generator: &'static str,
    pub report: &'static str,
    pub title: &'static str,
    pub period: JsonPeriod,
    pub employee: &'a str,
    pub manager: &'a str,
    pub filters: JsonFilters<'a>,
    pub totals: JsonTotals,
    pub pay: Option<JsonPay>,
    pub settings: JsonSettings<'a>,
    pub groups: Option<JsonGroups<'a>>,
    pub weekly: Option<JsonWeekly<'a>>,
    pub entries: Option<Vec<JsonEntry<'a>>>,
}

#[derive(Debug, Serialize)]
pub struct JsonPeriod {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct JsonFilters<'a> {
    pub project: Option<&'a str>,
    pub tag: Option<&'a str>,
    pub billable: &'static str,
    pub text: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct JsonSettings<'a> {
    pub pay_mode: PayMode,
    pub currency: Currency,
    /// The raw configured value: the monthly salary or the hourly rate, per `pay_mode`.
    pub amount: Decimal,
    pub required_hours_default: u32,
    pub required_note: &'a str,
    pub overtime: Overtime,
    pub deduct_missing: bool,
    pub rounding: Rounding,
    /// The saved zone name; `None` follows the computer.
    pub time_zone: Option<&'a str>,
}

#[derive(Debug, Serialize)]
pub struct JsonTotals {
    pub entries: usize,
    pub worked_minutes: i64,
    pub worked: String,
    pub worked_decimal_hours: String,
    pub required_minutes: i64,
    pub required: String,
    /// Signed: negative when hours are missing.
    pub difference_minutes: i64,
    /// Display text, for example `+5:45` or `−0:45` (U+2212); read `difference_minutes` for the value.
    pub difference: String,
}

/// Money fields are rounded decimal strings in the statement currency.
#[derive(Debug, Serialize)]
pub struct JsonPay {
    pub hourly_rate: String,
    /// Display text naming how the regular pay was worked out.
    pub regular_label: &'static str,
    pub regular_pay: String,
    pub overtime_minutes: i64,
    pub overtime_factor: Decimal,
    pub overtime_pay: String,
    pub total: String,
}

#[derive(Debug, Serialize)]
pub struct JsonGroups<'a> {
    pub by: GroupBy,
    pub rows: Vec<JsonGroupRow<'a>>,
}

#[derive(Debug, Serialize)]
pub struct JsonGroupRow<'a> {
    pub key: &'a str,
    /// Display name of the group (for example `No project`).
    pub name: &'a str,
    pub subtitle: Option<&'a str>,
    pub entries: u32,
    pub minutes: i64,
    pub hours: String,
    pub decimal_hours: String,
    /// Percent of the worked time with one decimal, no `%`.
    pub share: String,
}

#[derive(Debug, Serialize)]
pub struct JsonWeekly<'a> {
    pub columns: Vec<JsonWeekColumn<'a>>,
    pub rows: Vec<JsonWeekRow<'a>>,
    pub totals: &'a [i64],
    pub total: i64,
}

#[derive(Debug, Serialize)]
pub struct JsonWeekColumn<'a> {
    pub start: NaiveDate,
    pub end: NaiveDate,
    pub label: &'a str,
}

#[derive(Debug, Serialize)]
pub struct JsonWeekRow<'a> {
    pub name: &'a str,
    pub minutes: &'a [i64],
    pub total: i64,
}

/// `date`, `start` and `end` are local wall-clock values in the user's time zone, not UTC.
/// `end` is a local time of day; `end_date` is the local date it falls on.
/// `duration` is display text; `minutes` is the value.
#[derive(Debug, Serialize)]
pub struct JsonEntry<'a> {
    pub date: NaiveDate,
    pub start: String,
    pub end: String,
    pub end_date: NaiveDate,
    pub minutes: i64,
    pub duration: String,
    pub decimal_hours: String,
    pub project: &'a str,
    pub description: &'a str,
    pub tags: &'a [String],
    pub billable: bool,
}
