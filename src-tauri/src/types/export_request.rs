use serde::{Deserialize, Serialize};
use tallyhour_core::types::report::GroupBy;
use tallyhour_export::types::{ExportFormat, ExportOptions, ReportKind};
use ts_rs::TS;

use super::{PeriodInput, ReportFilterInput};

/// What the export dialog asks for: the Reports query plus the file format, report kind and options.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ExportRequest {
    pub period: PeriodInput,
    pub filter: ReportFilterInput,
    pub group_by: GroupBy,
    pub format: ExportFormat,
    pub kind: ReportKind,
    pub options: ExportOptions,
}
