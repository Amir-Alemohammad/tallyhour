use tallyhour_core::duration::DurationFormat;
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::{ProjectFilter, ReportFilter, ReportRow};
use tallyhour_core::types::tag::Tag;

use crate::types::{FilterOption, FilterOptions};

/// Builds the project and tag pickers from a period's unfiltered rows.
pub struct FilterOptionsBuilder;

impl FilterOptionsBuilder {
    /// Archived projects appear only with hours in the period or while they are the active filter.
    pub fn build(
        rows: &[ReportRow],
        projects: &[Project],
        tags: &[Tag],
        active: &ReportFilter,
    ) -> FilterOptions {
        FilterOptions {
            all_hours: DurationFormat::hm(rows.iter().map(|r| r.minutes).sum()),
            projects: projects
                .iter()
                .filter_map(|project| Self::project_option(rows, project, active))
                .collect(),
            tags: tags.iter().map(|tag| Self::tag_option(rows, tag)).collect(),
        }
    }

    fn project_option(
        rows: &[ReportRow],
        project: &Project,
        active: &ReportFilter,
    ) -> Option<FilterOption> {
        let minutes = Self::minutes_where(rows, |row| row.project_id == Some(project.id));
        let is_active = active.project == ProjectFilter::Only(project.id);
        (!project.archived || minutes > 0 || is_active).then(|| FilterOption {
            id: project.id.0,
            name: project.name.clone(),
            color: Some(project.color.clone()),
            hours: Self::hours(minutes),
        })
    }

    /// Rows carry tag names, which are unique.
    fn tag_option(rows: &[ReportRow], tag: &Tag) -> FilterOption {
        let minutes = Self::minutes_where(rows, |row| row.tag_names.contains(&tag.name));
        FilterOption {
            id: tag.id.0,
            name: tag.name.clone(),
            color: None,
            hours: Self::hours(minutes),
        }
    }

    fn minutes_where(rows: &[ReportRow], matches: impl Fn(&ReportRow) -> bool) -> i64 {
        rows.iter()
            .filter(|row| matches(row))
            .map(|row| row.minutes)
            .sum()
    }

    fn hours(minutes: i64) -> String {
        if minutes == 0 {
            String::new()
        } else {
            DurationFormat::hm(minutes)
        }
    }
}
