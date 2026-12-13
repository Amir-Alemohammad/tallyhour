use chrono::{Days, NaiveDate, NaiveDateTime, NaiveTime};

use crate::constants::{
    DATE_FORMAT, DATE_TEXT_LEN, SPAN_BAD_DATE, SPAN_BAD_TIME, SPAN_EQUAL_TIMES, SPAN_SKIPPED_TIME,
    TIME_FORMAT, TIME_TEXT_LEN,
};
use crate::types::{CoreError, LocalSpan};
use crate::zone::LocalZone;

impl LocalSpan {
    /// Parses strict `YYYY-MM-DD` and `HH:MM` text.
    pub fn parse(date: &str, from: &str, to: &str) -> Result<LocalSpan, CoreError> {
        Ok(LocalSpan {
            date: Self::parse_date(date)?,
            from: Self::parse_time(from)?,
            to: Self::parse_time(to)?,
        })
    }

    /// Resolves the span to UTC `(start, end)` epoch milliseconds in `zone`.
    pub fn to_utc(&self, zone: &dyn LocalZone) -> Result<(i64, i64), CoreError> {
        let end_date = self.end_date()?;
        let start = Self::resolve(zone, self.date.and_time(self.from))?;
        let end = Self::resolve(zone, end_date.and_time(self.to))?;
        Ok((start, end))
    }

    /// The local date and start time of an instant; `to` equals `from`.
    pub fn of_start(start_utc_ms: i64, zone: &dyn LocalZone) -> LocalSpan {
        let start = zone.local(start_utc_ms);
        LocalSpan {
            date: start.date(),
            from: start.time(),
            to: start.time(),
        }
    }

    /// The local date of the start, plus the local start and end times.
    pub fn of_entry(start_utc_ms: i64, end_utc_ms: i64, zone: &dyn LocalZone) -> LocalSpan {
        LocalSpan {
            to: zone.local(end_utc_ms).time(),
            ..Self::of_start(start_utc_ms, zone)
        }
    }

    pub fn date_text(&self) -> String {
        self.date.format(DATE_FORMAT).to_string()
    }

    pub fn from_text(&self) -> String {
        self.from.format(TIME_FORMAT).to_string()
    }

    pub fn to_text(&self) -> String {
        self.to.format(TIME_FORMAT).to_string()
    }

    fn end_date(&self) -> Result<NaiveDate, CoreError> {
        if self.to == self.from {
            return Err(Self::invalid(SPAN_EQUAL_TIMES));
        }
        if self.to > self.from {
            return Ok(self.date);
        }
        self.date
            .checked_add_days(Days::new(1))
            .ok_or_else(|| Self::invalid(SPAN_BAD_DATE))
    }

    fn resolve(zone: &dyn LocalZone, local: NaiveDateTime) -> Result<i64, CoreError> {
        zone.utc_ms(local)
            .ok_or_else(|| Self::invalid(SPAN_SKIPPED_TIME))
    }

    /// Strict `YYYY-MM-DD`: exactly `DATE_TEXT_LEN` characters, no short or padded forms.
    pub fn parse_date(text: &str) -> Result<NaiveDate, CoreError> {
        if text.len() != DATE_TEXT_LEN {
            return Err(Self::invalid(SPAN_BAD_DATE));
        }
        NaiveDate::parse_from_str(text, DATE_FORMAT).map_err(|_| Self::invalid(SPAN_BAD_DATE))
    }

    fn parse_time(text: &str) -> Result<NaiveTime, CoreError> {
        if text.len() != TIME_TEXT_LEN {
            return Err(Self::invalid(SPAN_BAD_TIME));
        }
        NaiveTime::parse_from_str(text, TIME_FORMAT).map_err(|_| Self::invalid(SPAN_BAD_TIME))
    }

    fn invalid(message: &str) -> CoreError {
        CoreError::InvalidSpan(message.to_string())
    }
}
