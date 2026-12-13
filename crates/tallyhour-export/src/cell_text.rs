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
    /// For the PDF and previews: empty text reads `—`, money is grouped with its symbol.
    pub fn display(cell: &Cell) -> String {
        match cell {
            Cell::Text(text) if text.is_empty() => EMPTY_TEXT.to_string(),
            Cell::Money(amount, currency) => MoneyFormat::format(*amount, *currency),
            Cell::Date(date) => DateLabels::day(*date),
            other => Self::common(other).unwrap_or_default(),
        }
    }

    /// A cell of a printed row (PDF and preview): an empty cell of a total row only pads it
    /// and prints blank; every other cell prints as `display`.
    pub fn printed(row: &Row, cell: &Cell) -> String {
        match cell {
            Cell::Text(text) if text.is_empty() && row.style == RowStyle::Total => String::new(),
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

    fn signed(minutes: i64) -> String {
        PayDifference {
            extra: minutes >= 0,
            minutes: minutes.abs(),
        }
        .signed_hm()
    }
}
