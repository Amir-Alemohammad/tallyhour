use std::path::Path;

use tallyhour_core::types::report::Report;
use tallyhour_core::types::Settings;
use tallyhour_export::types::{
    AppliedFilters, ExportFormat, ExportOptions, ReportKind, StatementInput,
};
use tallyhour_export::writers::Exporter;

use super::SaveTarget;
use crate::errors::AppError;
use crate::types::ExportSaved;

/// The owned data one export is rendered from, loaded under the database lock so the
/// rendering and the file write can run without it.
pub struct ExportJob {
    pub report: Report,
    pub settings: Settings,
    pub kind: ReportKind,
    pub format: ExportFormat,
    pub options: ExportOptions,
    pub filters: AppliedFilters,
    pub required_note: String,
}

impl ExportJob {
    /// The statement input the document builders and writers read.
    pub fn input(&self) -> StatementInput<'_> {
        StatementInput {
            report: &self.report,
            settings: &self.settings,
            kind: self.kind,
            options: self.options,
            filters: self.filters.clone(),
            required_note: self.required_note.clone(),
        }
    }

    /// Renders the export in its format and writes it to `path`.
    pub fn write_to(&self, path: &Path) -> Result<ExportSaved, AppError> {
        let bytes = Exporter::write(self.format, &self.input())?;
        SaveTarget::write(path, &bytes)
    }
}
