use chrono::NaiveDate;
use tallyhour_core::constants::MINUTES_PER_HOUR;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::project::Project;
use tallyhour_core::types::YearMonth;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::projects::ProjectRepo;

use super::input_rules::InputRules;
use super::project_hours::ProjectHours;
use super::project_palette::ProjectPalette;
use crate::constants::{
    EMPTY_PROJECT_NAME, INVALID_PROJECT_COLOR, INVALID_PROJECT_ESTIMATE, MAX_ESTIMATE_HOURS,
    PROJECT_PALETTE,
};
use crate::errors::AppError;
use crate::types::{ProjectInput, ProjectRowView, ProjectView, ProjectsPage};
use crate::views::ProjectRowMapper;

/// The Projects screen: listing with hours, and add, edit, archive and delete.
pub struct ProjectService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> ProjectService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> ProjectService<'a> {
        ProjectService { db, zone }
    }

    pub fn page(&self, include_archived: bool, today: NaiveDate) -> Result<ProjectsPage, AppError> {
        Ok(ProjectsPage {
            rows: self.rows(include_archived, today)?,
            palette: PROJECT_PALETTE
                .iter()
                .map(|color| color.to_string())
                .collect(),
            next_color: ProjectPalette::next(self.db)?.to_string(),
        })
    }

    pub fn add(&self, input: &ProjectInput) -> Result<ProjectView, AppError> {
        let checked = CheckedInput::of(input)?;
        let project = ProjectRepo::new(self.db).create(
            checked.name,
            checked.color,
            checked.billable_default,
            checked.estimate_minutes,
        )?;
        Ok(ProjectView::from(&project))
    }

    /// Replaces the fields; the project stays archived or active as it was.
    pub fn edit(&self, id: i64, input: &ProjectInput) -> Result<ProjectView, AppError> {
        let checked = CheckedInput::of(input)?;
        let repo = ProjectRepo::new(self.db);
        let existing = repo.get(ProjectId(id))?;
        let project = Project {
            id: existing.id,
            name: checked.name.to_string(),
            color: checked.color.to_string(),
            billable_default: checked.billable_default,
            estimate_minutes: checked.estimate_minutes,
            archived: existing.archived,
        };
        repo.update(&project)?;
        Ok(ProjectView::from(&project))
    }

    pub fn set_archived(&self, id: i64, archived: bool) -> Result<ProjectView, AppError> {
        let repo = ProjectRepo::new(self.db);
        repo.set_archived(ProjectId(id), archived)?;
        Ok(ProjectView::from(&repo.get(ProjectId(id))?))
    }

    pub fn delete(&self, id: i64) -> Result<(), AppError> {
        Ok(ProjectRepo::new(self.db).delete(ProjectId(id))?)
    }

    fn rows(
        &self,
        include_archived: bool,
        today: NaiveDate,
    ) -> Result<Vec<ProjectRowView>, AppError> {
        let projects = ProjectRepo::new(self.db).list(include_archived)?;
        let month = ProjectHours::month(self.db, self.zone, YearMonth::of(today))?;
        let total = ProjectHours::all_time(self.db)?;
        Ok(projects
            .iter()
            .map(|project| {
                let minutes = |hours: &std::collections::HashMap<ProjectId, i64>| {
                    hours.get(&project.id).copied().unwrap_or(0)
                };
                ProjectRowMapper::row(project, minutes(&month), minutes(&total))
            })
            .collect())
    }
}

/// A project dialog input that passed every check.
struct CheckedInput<'i> {
    name: &'i str,
    color: &'i str,
    billable_default: bool,
    estimate_minutes: Option<i64>,
}

impl<'i> CheckedInput<'i> {
    fn of(input: &'i ProjectInput) -> Result<CheckedInput<'i>, AppError> {
        let name = InputRules::required(&input.name, EMPTY_PROJECT_NAME)?;
        if !InputRules::hex_color(&input.color) {
            return Err(AppError::InvalidInput(INVALID_PROJECT_COLOR.to_string()));
        }
        Ok(CheckedInput {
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
