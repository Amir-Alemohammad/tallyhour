use tallyhour_core::report::builder::ReportBuilder;
use tallyhour_core::types::report::{GroupBy, ReportFilter, ReportInput};
use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;
use tallyhour_store::repos::month_overrides::MonthOverrideRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::settings::SettingsRepo;
use tallyhour_store::repos::tags::TagRepo;

use super::EntriesInPeriod;
use crate::errors::AppError;
use crate::types::SalaryPreview;
use crate::views::SalaryPreviewMapper;

/// The salary statement for a period, built by the same report rules as Reports.
pub struct SalaryPreviewService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> SalaryPreviewService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> SalaryPreviewService<'a> {
        SalaryPreviewService { db, zone }
    }

    pub fn preview(&self, period: Period) -> Result<SalaryPreview, AppError> {
        let settings = SettingsRepo::new(self.db).load()?;
        let required =
            MonthOverrideRepo::new(self.db).required_hours(settings.required_hours_default)?;
        let entries = EntriesInPeriod::finished(self.db, self.zone, &period)?;
        let projects = ProjectRepo::new(self.db).list(true)?;
        let tags = TagRepo::new(self.db).list()?;
        let report = ReportBuilder::try_build(&ReportInput {
            entries: &entries,
            projects: &projects,
            tags: &tags,
            settings: &settings,
            required: &required,
            period,
            filter: ReportFilter::default(),
            group_by: GroupBy::Project,
            zone: self.zone,
        })?;
        Ok(SalaryPreviewMapper::view(&report, &settings))
    }
}
