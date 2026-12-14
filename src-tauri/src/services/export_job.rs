use std::path::Path;

use tallyhour_core::types::report::Report;
use tallyhour_core::types::Settings;
use tallyhour_export::types::{
    AppliedFilters, ExportFormat, ExportOptions, ReportKind, StatementInput,
};
use tallyhour_export::writers::Exporter;

use super::SaveTarget;
use crate::errors::AppError;
use crate::types::{ExportRequest, ExportSaved, ZoneSnapshot};

/// The owned data one export is rendered from, loaded under the database lock so the
/// rendering and the file write can run without it.
pub struct ExportJob {
    file_name: String,
    report: Report,
    settings: Settings,
    kind: ReportKind,
    format: ExportFormat,
    options: ExportOptions,
    filters: AppliedFilters,
    required_note: String,
    zone: ZoneSnapshot,
}

impl ExportJob {
    /// Kind, format and options come from `request`; `file_name` is built from the
    /// period the caller already parsed.
    pub fn new(
        request: &ExportRequest,
        file_name: String,
        report: Report,
        settings: Settings,
        filters: AppliedFilters,
        required_note: String,
        zone: ZoneSnapshot,
    ) -> ExportJob {
        ExportJob {
            file_name,
            report,
            settings,
            kind: request.kind,
            format: request.format,
            options: request.options,
            filters,
            required_note,
            zone,
        }
    }

    /// The suggested file name, `ExportFileName` of the request's period.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    /// The statement input the document builders and writers read.
    pub fn input(&self) -> StatementInput<'_> {
        StatementInput {
            report: &self.report,
            settings: &self.settings,
            kind: self.kind,
            options: self.options,
            filters: self.filters.clone(),
            required_note: self.required_note.clone(),
            zone_label: self.zone.label.clone(),
            zone_name: self.zone.name.clone(),
        }
    }

    /// Renders the export in its format and writes it to `path`.
    pub fn write_to(&self, path: &Path) -> Result<ExportSaved, AppError> {
        let bytes = Exporter::write(self.format, &self.input())?;
        SaveTarget::write(path, &bytes)
    }
}
