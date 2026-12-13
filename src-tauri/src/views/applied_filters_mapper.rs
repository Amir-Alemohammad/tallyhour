use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::{ProjectFilter, ReportFilter, TagFilter};
use tallyhour_core::types::tag::Tag;
use tallyhour_export::types::AppliedFilters;

use super::CatalogLookup;
use crate::errors::AppError;

/// Names the filters in force for an export.
pub struct AppliedFiltersMapper;

impl AppliedFiltersMapper {
    /// Unlike the Reports view, an export of a filter whose project or tag is gone is refused.
    pub fn of(
        filter: &ReportFilter,
        projects: &[Project],
        tags: &[Tag],
    ) -> Result<AppliedFilters, AppError> {
        let lookup = CatalogLookup::new(projects.to_vec(), tags.to_vec());
        Ok(AppliedFilters {
            project: match filter.project {
                ProjectFilter::Any => None,
                ProjectFilter::Only(id) => Some(Self::found(lookup.find_project(id))?),
            },
            tag: match filter.tag {
                TagFilter::Any => None,
                TagFilter::Only(id) => Some(Self::found(lookup.find_tag(id))?),
            },
            billable: filter.billable,
        })
    }

    fn found(name: Option<&str>) -> Result<String, AppError> {
        name.map(str::to_string).ok_or(AppError::NotFound)
    }
}
