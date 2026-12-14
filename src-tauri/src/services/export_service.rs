use std::path::PathBuf;

use chrono::NaiveTime;
use tallyhour_core::period_range::PeriodRange;
use tallyhour_core::types::Period;
use tallyhour_core::zone::{LocalZone, ZoneLabel};
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::file_name::ExportFileName;
use tallyhour_export::section_plan::SectionPlan;
use tallyhour_export::types::ExportFormat;
use tallyhour_export::writers::TextPreview;
use tallyhour_store::database::Database;

use super::{ExportJob, ReportQueryParser, ReportSource, SaveTarget};
use crate::errors::AppError;
use crate::types::{ExportPreview, ExportRequest, ExportSaved};
use crate::views::{AppliedFiltersMapper, ExportPreviewMapper, RequiredNoteMapper};

/// Previews and writes the exports; every figure comes from the same build as Reports.
pub struct ExportService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
    zone_name: &'a str,
}

impl<'a> ExportService<'a> {
    /// `zone_name` is the IANA name of `zone`, stated in every export.
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone, zone_name: &'a str) -> ExportService<'a> {
        ExportService {
            db,
            zone,
            zone_name,
        }
    }

    pub fn file_name(request: &ExportRequest) -> Result<String, AppError> {
        let period = ReportQueryParser::period(&request.period)?;
        Ok(Self::name_of(request, &period))
    }

    fn name_of(request: &ExportRequest, period: &Period) -> String {
        ExportFileName::of(request.kind, period, request.format)
    }

    pub fn preview(&self, request: &ExportRequest) -> Result<ExportPreview, AppError> {
        let job = self.load(request)?;
        let input = job.input();
        Ok(ExportPreview {
            file_name: job.file_name().to_string(),
            locked: SectionPlan::locked(request.kind),
            page: (request.format == ExportFormat::Pdf)
                .then(|| ExportPreviewMapper::page(&DocumentBuilder::build(&input))),
            text: TextPreview::of(request.format, &input)?,
        })
    }

    /// Writes to the path the user picked; a cancelled dialog (`None`) loads and writes
    /// nothing. `load` runs only after the target is resolved, so the caller can hold its
    /// database lock for the load alone.
    pub fn save_if_picked(
        request: &ExportRequest,
        picked: Option<PathBuf>,
        load: impl FnOnce() -> Result<ExportJob, AppError>,
    ) -> Result<Option<ExportSaved>, AppError> {
        picked
            .map(|path| {
                let target = SaveTarget::resolve(path, request.format.extension())?;
                load()?.write_to(&target)
            })
            .transpose()
    }

    /// Loads and builds the report of the request into an owned job; the only step that
    /// reads the database.
    pub fn load(&self, request: &ExportRequest) -> Result<ExportJob, AppError> {
        let period = ReportQueryParser::period(&request.period)?;
        let filter = ReportQueryParser::filter(&request.filter);
        let source = ReportSource::load(self.db, self.zone, &period)?;
        let filters = AppliedFiltersMapper::of(&filter, &source.projects, &source.tags)?;
        let report = source.build(period, filter, request.group_by, self.zone)?;
        Ok(ExportJob::new(
            request,
            Self::name_of(request, &period),
            report,
            source.settings,
            filters,
            RequiredNoteMapper::note(&period, &source.required).text,
            self.zone_label(&period),
        ))
    }

    /// The zone and its offset at the start of the period.
    fn zone_label(&self, period: &Period) -> String {
        let midnight = period.start.and_time(NaiveTime::MIN);
        let start_ms = self
            .zone
            .utc_ms(midnight)
            .unwrap_or_else(|| PeriodRange::utc_bounds(period).0);
        ZoneLabel::at(self.zone_name, self.zone, start_ms)
    }
}
