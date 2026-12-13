use tallyhour_core::types::report::BillableFilter;

/// The report filters in force, with project and tag names already resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedFilters {
    pub project: Option<String>,
    pub tag: Option<String>,
    pub billable: BillableFilter,
}
