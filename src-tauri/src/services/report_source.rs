use tallyhour_core::report::builder::ReportBuilder;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::entry::TimeEntry;
use tallyhour_core::types::project::Project;
use tallyhour_core::types::report::{GroupBy, Report, ReportFilter, ReportInput};
use tallyhour_core::types::tag::Tag;
use tallyhour_core::types::{Period, Settings};
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::repos::tags::TagRepo;

use super::EntriesInPeriod;
use crate::errors::AppError;

/// Everything stored that a report of one period is built from.
pub struct ReportSource {
    pub settings: Settings,
    pub required: RequiredHours,
    pub entries: Vec<TimeEntry>,
    pub projects: Vec<Project>,
    pub tags: Vec<Tag>,
}

impl ReportSource {
    pub fn load(
        db: &Database,
        zone: &dyn LocalZone,
        period: &Period,
    ) -> Result<ReportSource, AppError> {
        let settings = SettingsRepo::new(db).load()?;
        Ok(ReportSource {
            required: MonthOverrideRepo::new(db).required_hours(settings.required_hours_default)?,
            entries: EntriesInPeriod::finished(db, zone, period)?,
            projects: ProjectRepo::new(db).list(true)?,
            tags: TagRepo::new(db).list()?,
            settings,
        })
    }

    pub fn build(
        &self,
        period: Period,
        filter: ReportFilter,
        group_by: GroupBy,
        zone: &dyn LocalZone,
    ) -> Result<Report, AppError> {
        Ok(ReportBuilder::try_build(&ReportInput {
            entries: &self.entries,
            projects: &self.projects,
            tags: &self.tags,
            settings: &self.settings,
            required: &self.required,
            period,
            filter,
            group_by,
            zone,
        })?)
    }
}
