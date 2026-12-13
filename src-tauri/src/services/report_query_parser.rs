use tallyhour_core::types::ids::{ProjectId, TagId};
use tallyhour_core::types::report::{BillableFilter, ProjectFilter, ReportFilter, TagFilter};
use tallyhour_core::types::{LocalSpan, Period};

use crate::constants::INVALID_PERIOD;
use crate::errors::AppError;
use crate::types::{BillableChoice, PeriodInput, ReportFilterInput};

/// Turns report requests from the UI into validated core values.
pub struct ReportQueryParser;

impl ReportQueryParser {
    pub fn period(input: &PeriodInput) -> Result<Period, AppError> {
        let start = LocalSpan::parse_date(&input.start).map_err(Self::invalid_period)?;
        let end = LocalSpan::parse_date(&input.end).map_err(Self::invalid_period)?;
        Period::new(start, end).map_err(Self::invalid_period)
    }

    pub fn filter(input: &ReportFilterInput) -> ReportFilter {
        ReportFilter {
            project: input
                .project_id
                .map_or(ProjectFilter::Any, |id| ProjectFilter::Only(ProjectId(id))),
            tag: input
                .tag_id
                .map_or(TagFilter::Any, |id| TagFilter::Only(TagId(id))),
            billable: match input.billable {
                BillableChoice::Any => BillableFilter::Any,
                BillableChoice::Yes => BillableFilter::Yes,
                BillableChoice::No => BillableFilter::No,
            },
        }
    }

    /// At least one row, so a page is never empty by request.
    pub fn detail_limit(limit: u32) -> usize {
        limit.max(1) as usize
    }

    fn invalid_period<E>(_: E) -> AppError {
        AppError::InvalidInput(INVALID_PERIOD.to_string())
    }
}
