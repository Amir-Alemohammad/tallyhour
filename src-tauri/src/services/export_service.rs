use std::path::{Path, PathBuf};

use tallyhour_core::types::Period;
use tallyhour_core::zone::LocalZone;
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::file_name::ExportFileName;
use tallyhour_export::section_plan::SectionPlan;
use tallyhour_export::types::{ExportFormat, StatementInput};
use tallyhour_export::writers::{Exporter, TextPreview};
use tallyhour_store::database::Database;

use super::{ReportQueryParser, ReportSource};
use crate::errors::AppError;
use crate::types::{ExportPreview, ExportRequest, ExportSaved};
use crate::views::{AppliedFiltersMapper, ExportPreviewMapper, RequiredNoteMapper};

/// Previews and writes the exports; every figure comes from the same build as Reports.
pub struct ExportService<'a> {
    db: &'a Database,
    zone: &'a dyn LocalZone,
}

impl<'a> ExportService<'a> {
    pub fn new(db: &'a Database, zone: &'a dyn LocalZone) -> ExportService<'a> {
        ExportService { db, zone }
    }

    pub fn file_name(request: &ExportRequest) -> Result<String, AppError> {
        let period = ReportQueryParser::period(&request.period)?;
        Ok(Self::name_of(request, &period))
    }

    fn name_of(request: &ExportRequest, period: &Period) -> String {
        ExportFileName::of(request.kind, period, request.format)
    }

    pub fn preview(&self, request: &ExportRequest) -> Result<ExportPreview, AppError> {
        let period = ReportQueryParser::period(&request.period)?;
        let file_name = Self::name_of(request, &period);
        self.with_input(request, period, |input| {
            let is_pdf = request.format == ExportFormat::Pdf;
            Ok(ExportPreview {
                file_name,
                locked: SectionPlan::locked(request.kind),
                page: is_pdf.then(|| ExportPreviewMapper::page(&DocumentBuilder::build(input))),
                text: TextPreview::of(request.format, input)?,
            })
        })
    }

    pub fn write_to(&self, request: &ExportRequest, path: &Path) -> Result<ExportSaved, AppError> {
        let period = ReportQueryParser::period(&request.period)?;
        let bytes = self.with_input(request, period, |input| {
            Ok(Exporter::write(request.format, input)?)
        })?;
        std::fs::write(path, bytes).map_err(|error| AppError::Io(error.to_string()))?;
        Ok(ExportSaved {
            file_name: path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            path: path.to_string_lossy().into_owned(),
        })
    }

    /// Writes to the path the user picked; a cancelled dialog (`None`) writes nothing.
    pub fn save_if_picked(
        &self,
        request: &ExportRequest,
        picked: Option<PathBuf>,
    ) -> Result<Option<ExportSaved>, AppError> {
        picked
            .map(|path| self.write_to(request, &Self::with_extension(path, request.format)))
            .transpose()
    }

    /// Adds the format's extension unless the path already ends with it; a trailing dot is dropped.
    fn with_extension(path: PathBuf, format: ExportFormat) -> PathBuf {
        let wanted = format.extension();
        let has_it = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(wanted));
        if has_it {
            return path;
        }
        let mut name = path.into_os_string();
        if name.to_string_lossy().ends_with('.') {
            name = name
                .to_string_lossy()
                .trim_end_matches('.')
                .to_owned()
                .into();
        }
        name.push(".");
        name.push(wanted);
        PathBuf::from(name)
    }

    /// Loads and builds the report of the request, then hands the statement input to `f`.
    fn with_input<T>(
        &self,
        request: &ExportRequest,
        period: Period,
        f: impl FnOnce(&StatementInput) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let filter = ReportQueryParser::filter(&request.filter);
        let source = ReportSource::load(self.db, self.zone, &period)?;
        let filters = AppliedFiltersMapper::of(&filter, &source.projects, &source.tags)?;
        let report = source.build(period, filter, request.group_by, self.zone)?;
        f(&StatementInput {
            report: &report,
            settings: &source.settings,
            kind: request.kind,
            options: request.options,
            filters,
            required_note: RequiredNoteMapper::note(&period, &source.required).text,
        })
    }
}
