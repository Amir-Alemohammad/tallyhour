use tallyhour_core::constants::DATE_FORMAT;
use tallyhour_core::types::Period;

use crate::types::PeriodView;

pub struct PeriodViewMapper;

impl PeriodViewMapper {
    pub fn view(period: &Period) -> PeriodView {
        PeriodView {
            start: period.start.format(DATE_FORMAT).to_string(),
            end: period.end.format(DATE_FORMAT).to_string(),
            label: period.label(),
        }
    }
}
