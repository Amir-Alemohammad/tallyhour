use tallyhour_core::report::rows::ReportRows;
use tallyhour_core::types::report::ReportFilter;
use tallyhour_core::zone::LocalZone;
use tallyhour_store::database::Database;

use super::{ReportQueryParser, ReportSource};
use crate::errors::AppError;
use crate::types::{ReportQuery, ReportView};
use crate::views::{FilterOptionsBuilder, ReportViewMapper};

/// Builds the Reports screen for a query.
pub struct ReportService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> ReportService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> ReportService<'a> {
        ReportService { db, zone }
    }

    pub fn report(&self, query: &ReportQuery) -> Result<ReportView, AppError> {
        let period = ReportQueryParser::period(&query.period)?;
        let filter = ReportQueryParser::filter(&query.filter);
        let source = ReportSource::load(self.db, self.zone, &period)?;
        let report = source.build(period, filter, query.group_by, self.zone)?;
        // The pickers list the period's hours whatever is filtered.
        let unfiltered = ReportRows::build(
            &source.entries,
            &source.projects,
            &source.tags,
            &period,
            &ReportFilter::default(),
            source.settings.rounding,
            self.zone,
        );
        let options =
            FilterOptionsBuilder::build(&unfiltered, &source.projects, &source.tags, &filter);
        Ok(ReportViewMapper::new(&source, self.zone).view(
            &report,
            options,
            ReportQueryParser::detail_limit(query.detail_limit),
        ))
    }
}
