use tallyhour_core::types::{LocalSpan, Period};

use crate::constants::INVALID_PERIOD;
use crate::errors::AppError;
use crate::types::PeriodInput;

/// Turns report requests from the UI into validated core values.
pub struct ReportQueryParser;

impl ReportQueryParser {
    pub fn period(input: &PeriodInput) -> Result<Period, AppError> {
        let start = LocalSpan::parse_date(&input.start).map_err(Self::invalid_period)?;
        let end = LocalSpan::parse_date(&input.end).map_err(Self::invalid_period)?;
        Period::new(start, end).map_err(Self::invalid_period)
    }

    fn invalid_period<E>(_: E) -> AppError {
        AppError::InvalidInput(INVALID_PERIOD.to_string())
    }
}
