use tallyhour_core::types::report::{GroupBy, ReportFilter};
use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;

use super::ReportSource;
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
        let source = ReportSource::load(self.db, self.zone, &period)?;
        let report = source.build(period, ReportFilter::default(), GroupBy::Project, self.zone)?;
        Ok(SalaryPreviewMapper::view(&report, &source.settings))
    }
}
