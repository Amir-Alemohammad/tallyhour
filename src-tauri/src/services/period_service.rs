use chrono::NaiveDate;
use tallyhour_core::period::PeriodPresets;

use super::ReportQueryParser;
use crate::constants::PRESET_LABELS;
use crate::errors::AppError;
use crate::types::{PeriodInput, PeriodView, PresetView};
use crate::views::PeriodViewMapper;

/// The period picker's quick periods and the previous/next arrows.
pub struct PeriodService;

impl PeriodService {
    pub fn presets(today: NaiveDate) -> Vec<PresetView> {
        PeriodPresets::all()
            .into_iter()
            .zip(PRESET_LABELS)
            .map(|(kind, label)| PresetView {
                kind,
                label: label.to_string(),
                period: PeriodViewMapper::view(&PeriodPresets::resolve(kind, today)),
            })
            .collect()
    }

    /// Moves the period one step; `direction` counts only by its sign.
    pub fn shift(input: &PeriodInput, direction: i32) -> Result<PeriodView, AppError> {
        let period = ReportQueryParser::period(input)?;
        Ok(PeriodViewMapper::view(&period.shift(direction.signum())))
    }
}
