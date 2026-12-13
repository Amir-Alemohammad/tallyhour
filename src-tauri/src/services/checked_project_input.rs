use tallyhour_core::color::HexColor;
use tallyhour_core::constants::MINUTES_PER_HOUR;

use super::input_rules::InputRules;
use crate::constants::{
    EMPTY_PROJECT_NAME, INVALID_PROJECT_COLOR, INVALID_PROJECT_ESTIMATE, MAX_ESTIMATE_HOURS,
};
use crate::errors::AppError;
use crate::types::ProjectInput;

/// A project dialog input that passed every check.
pub(super) struct CheckedProjectInput<'i> {
    pub name: &'i str,
    pub color: &'i str,
    pub billable_default: bool,
    pub estimate_minutes: Option<i64>,
}

impl<'i> CheckedProjectInput<'i> {
    pub fn of(input: &'i ProjectInput) -> Result<CheckedProjectInput<'i>, AppError> {
        let name = InputRules::required(&input.name, EMPTY_PROJECT_NAME)?;
        if !HexColor::is_valid(&input.color) {
            return Err(AppError::InvalidInput(INVALID_PROJECT_COLOR.to_string()));
        }
        Ok(CheckedProjectInput {
            name,
            color: &input.color,
            billable_default: input.billable_default,
            estimate_minutes: Self::estimate_minutes(&input.estimate_hours)?,
        })
    }

    /// Typed whole hours as minutes; `0` means no estimate.
    fn estimate_minutes(text: &str) -> Result<Option<i64>, AppError> {
        let hours = InputRules::whole_number(text, 0..=MAX_ESTIMATE_HOURS)
            .ok_or_else(|| AppError::InvalidInput(INVALID_PROJECT_ESTIMATE.to_string()))?;
        Ok((hours > 0).then_some(i64::from(hours) * MINUTES_PER_HOUR))
    }
}
