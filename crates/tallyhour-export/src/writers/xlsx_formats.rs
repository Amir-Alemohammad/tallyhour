use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use rust_xlsxwriter::{ExcelDateTime, Format, Worksheet, XlsxError};
use tallyhour_core::constants::{MINUTES_PER_DAY, MINUTES_PER_HOUR};
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::types::Currency;

use crate::cell_text::CellText;
use crate::constants::{
    XLSX_DATE_FORMAT, XLSX_DECIMAL_FORMAT, XLSX_DURATION_FORMAT, XLSX_INTEGER_FORMAT,
    XLSX_SHARE_FORMAT, XLSX_TIME_FORMAT,
};
use crate::types::Cell;

/// The cell formats of a workbook and the one place a `Cell` becomes a worksheet value.
pub struct XlsxFormats;

impl XlsxFormats {
    pub fn header() -> Format {
        Format::new().set_bold()
    }

    pub fn bold() -> Format {
        Format::new().set_bold()
    }

    pub fn duration() -> Format {
        Format::new().set_num_format(XLSX_DURATION_FORMAT)
    }

    pub fn decimal() -> Format {
        Format::new().set_num_format(XLSX_DECIMAL_FORMAT)
    }

    pub fn share() -> Format {
        Format::new().set_num_format(XLSX_SHARE_FORMAT)
    }

    pub fn date() -> Format {
        Format::new().set_num_format(XLSX_DATE_FORMAT)
    }

    pub fn time() -> Format {
        Format::new().set_num_format(XLSX_TIME_FORMAT)
    }

    /// `"$"#,##0.00`, `"€"#,##0.00` or `#,##0 "IRT"`.
    pub fn money(currency: Currency) -> Format {
        let digits = match currency.decimals() {
            0 => XLSX_INTEGER_FORMAT.to_string(),
            places => format!("{XLSX_INTEGER_FORMAT}.{}", "0".repeat(places as usize)),
        };
        let symbol = format!("\"{}\"", currency.symbol());
        let format = if currency.symbol_after() {
            format!("{digits} {symbol}")
        } else {
            format!("{symbol}{digits}")
        };
        Format::new().set_num_format(format)
    }

    pub fn write_cell(
        sheet: &mut Worksheet,
        row: u32,
        col: u16,
        cell: &Cell,
        bold: bool,
    ) -> Result<(), XlsxError> {
        let style = |format: Format| if bold { format.set_bold() } else { format };
        match cell {
            Cell::Text(text) => {
                sheet.write_string_with_format(row, col, text, &style(Format::new()))?
            }
            Cell::Bool(_) | Cell::EndTime(..) => sheet.write_string_with_format(
                row,
                col,
                CellText::plain(cell),
                &style(Format::new()),
            )?,
            Cell::Minutes(minutes) => sheet.write_number_with_format(
                row,
                col,
                Self::days(*minutes),
                &style(Self::duration()),
            )?,
            // Excel cannot show a negative `[h]:mm` value (it prints `####`), and the row label
            // (`Extra hours` / `Missing hours`) already carries the sign, so only the size is stored.
            Cell::SignedMinutes(minutes) => sheet.write_number_with_format(
                row,
                col,
                Self::days(minutes.abs()),
                &style(Self::duration()),
            )?,
            Cell::DecimalHours(minutes) => sheet.write_number_with_format(
                row,
                col,
                *minutes as f64 / MINUTES_PER_HOUR as f64,
                &style(Self::decimal()),
            )?,
            Cell::Share(share) => sheet.write_number_with_format(
                row,
                col,
                Self::number(*share),
                &style(Self::share()),
            )?,
            Cell::Money(amount, currency) => sheet.write_number_with_format(
                row,
                col,
                Self::number(MoneyFormat::round(*amount, *currency)),
                &style(Self::money(*currency)),
            )?,
            Cell::Count(count) => {
                sheet.write_number_with_format(row, col, *count, &style(Format::new()))?
            }
            Cell::Date(date) => sheet.write_datetime_with_format(
                row,
                col,
                &Self::date_value(*date)?,
                &style(Self::date()),
            )?,
            Cell::Time(time) => sheet.write_datetime_with_format(
                row,
                col,
                &Self::time_value(*time)?,
                &style(Self::time()),
            )?,
        };
        Ok(())
    }

    /// Minutes as the fraction of days a `[h]:mm` cell holds.
    fn days(minutes: i64) -> f64 {
        minutes as f64 / MINUTES_PER_DAY as f64
    }

    /// The only `Decimal` to `f64` conversion of the XLSX writer.
    fn number(value: Decimal) -> f64 {
        value.to_f64().unwrap_or_default()
    }

    fn date_value(date: NaiveDate) -> Result<ExcelDateTime, XlsxError> {
        ExcelDateTime::from_ymd(date.year() as u16, date.month() as u8, date.day() as u8)
    }

    fn time_value(time: NaiveTime) -> Result<ExcelDateTime, XlsxError> {
        ExcelDateTime::from_hms(time.hour() as u16, time.minute() as u8, 0)
    }
}
