use tallyhour_core::constants::MINUTES_PER_HOUR;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::project::Project;

use crate::constants::FULL_PERCENT;
use crate::types::ProjectRowView;

/// Builds the Projects screen rows.
pub struct ProjectRowMapper;

impl ProjectRowMapper {
    pub fn row(project: &Project, month_minutes: i64, total_minutes: i64) -> ProjectRowView {
        let estimate = project.estimate_minutes;
        ProjectRowView {
            id: project.id.0,
            name: project.name.clone(),
            color: project.color.clone(),
            billable_default: project.billable_default,
            archived: project.archived,
            estimate_hours: estimate.map(|minutes| minutes / MINUTES_PER_HOUR),
            month_minutes,
            month_label: DurationFormat::hm(month_minutes),
            estimate_percent: estimate.map(|e| Self::percent(total_minutes, e)),
            estimate_label: estimate.map(|e| Self::label(total_minutes, e)),
        }
    }

    /// Whole percent of the estimate used, floored and capped at 100.
    fn percent(total_minutes: i64, estimate_minutes: i64) -> u32 {
        if estimate_minutes <= 0 {
            return 0;
        }
        (total_minutes * FULL_PERCENT / estimate_minutes).clamp(0, FULL_PERCENT) as u32
    }

    fn label(total_minutes: i64, estimate_minutes: i64) -> String {
        let worked = (total_minutes + MINUTES_PER_HOUR / 2) / MINUTES_PER_HOUR;
        format!(
            "{worked} of {} h, all time",
            estimate_minutes / MINUTES_PER_HOUR
        )
    }
}
