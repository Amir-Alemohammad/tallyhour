use tallyhour_core::types::report::BillableFilter;

use crate::constants::{
    FILTER_BILLABLE_ONLY, FILTER_NON_BILLABLE_ONLY, FILTER_PROJECT_LABEL, FILTER_SEPARATOR,
    FILTER_TAG_LABEL,
};
use crate::types::AppliedFilters;

pub struct FilterText;

impl FilterText {
    /// `Project: X · Tag: Y · Billable only`; `None` when nothing is filtered.
    pub fn describe(filters: &AppliedFilters) -> Option<String> {
        let parts: Vec<String> = [
            filters
                .project
                .as_ref()
                .map(|name| format!("{FILTER_PROJECT_LABEL}: {name}")),
            filters
                .tag
                .as_ref()
                .map(|name| format!("{FILTER_TAG_LABEL}: {name}")),
            Self::billable(filters.billable).map(str::to_string),
        ]
        .into_iter()
        .flatten()
        .collect();
        (!parts.is_empty()).then(|| parts.join(FILTER_SEPARATOR))
    }

    fn billable(filter: BillableFilter) -> Option<&'static str> {
        match filter {
            BillableFilter::Any => None,
            BillableFilter::Yes => Some(FILTER_BILLABLE_ONLY),
            BillableFilter::No => Some(FILTER_NON_BILLABLE_ONLY),
        }
    }
}
