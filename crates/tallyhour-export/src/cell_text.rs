use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::labels::DateLabels;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::number_text::NumberText;
use tallyhour_core::types::pay::PayDifference;

use crate::constants::{
    DATE_ISO_FORMAT, EMPTY_TEXT, END_DAY_MARKER_PREFIX, END_DAY_MARKER_SUFFIX, NO, PERCENT_SIGN,
    TIME_HM_FORMAT, YES,
};
use crate::types::{Cell, Row, RowStyle};

/// The one place cells become text.
pub struct CellText;

impl CellText {
    /// For the text preview and as the fallback of `printed_cell`: empty text reads `—`, money is
    /// grouped with its symbol, durations read `h:mm`.
    pub fn display(cell: &Cell) -> String {
        match cell {
            Cell::Text(text) if text.is_empty() => EMPTY_TEXT.to_string(),
            Cell::Money(amount, currency) => MoneyFormat::format(*amount, *currency),
            Cell::Date(date) => DateLabels::day(*date),
            other => Self::common(other).unwrap_or_default(),
        }
    }

    /// A cell of a printed row (PDF and the Export preview): an empty cell of a total row only
    /// pads it and prints blank; every other cell prints as `printed_cell`.
    pub fn printed(row: &Row, cell: &Cell) -> String {
        if Self::is_padding(row, cell) {
            String::new()
        } else {
            Self::printed_cell(cell)
        }
    }

    /// A cell of a worksheet row in the text preview: padding blank, durations as `h:mm`.
    pub fn listed(row: &Row, cell: &Cell) -> String {
        if Self::is_padding(row, cell) {
            String::new()
        } else {
            Self::display(cell)
        }
    }

    /// A lone cell as printed: durations read `34h 00m` so they cannot pass for a clock time.
    pub fn printed_cell(cell: &Cell) -> String {
        match cell {
            Cell::Minutes(minutes) => DurationFormat::hours_minutes(*minutes),
            Cell::SignedMinutes(minutes) => {
                Self::signed_difference(*minutes).signed_hours_minutes()
            }
            other => Self::display(other),
        }
    }

    /// For CSV: money is ungrouped without symbol, dates are ISO, empty text stays empty.
    pub fn plain(cell: &Cell) -> String {
        match cell {
            Cell::Money(amount, currency) => MoneyFormat::plain(*amount, *currency),
            Cell::Date(date) => date.format(DATE_ISO_FORMAT).to_string(),
            other => Self::common(other).unwrap_or_default(),
        }
    }

    /// The text both forms share; `None` for the kinds that differ (money, dates).
    fn common(cell: &Cell) -> Option<String> {
        let text = match cell {
            Cell::Text(text) => text.clone(),
            Cell::Minutes(minutes) => DurationFormat::hm(*minutes),
            Cell::SignedMinutes(minutes) => Self::signed(*minutes),
            Cell::DecimalHours(minutes) => NumberText::decimal_hours(*minutes),
            Cell::Share(share) => {
                format!(
                    "{}{PERCENT_SIGN}",
                    NumberText::percent(*share, Decimal::ONE)
                )
            }
            Cell::Count(count) => count.to_string(),
            Cell::Time(time) => time.format(TIME_HM_FORMAT).to_string(),
            Cell::EndTime(time, days) => format!(
                "{}{END_DAY_MARKER_PREFIX}{days}{END_DAY_MARKER_SUFFIX}",
                time.format(TIME_HM_FORMAT)
            ),
            Cell::Bool(value) => (if *value { YES } else { NO }).to_string(),
            Cell::Money(..) | Cell::Date(..) => return None,
        };
        Some(text)
    }

    /// Whether this is the empty filler cell of a total row.
    fn is_padding(row: &Row, cell: &Cell) -> bool {
        matches!(cell, Cell::Text(text) if text.is_empty()) && row.style == RowStyle::Total
    }

    fn signed(minutes: i64) -> String {
        Self::signed_difference(minutes).signed_hm()
    }

    fn signed_difference(minutes: i64) -> PayDifference {
        PayDifference {
            extra: minutes >= 0,
            minutes: minutes.abs(),
        }
    }
}
