use tallyhour_core::period::PeriodPresets;
use tallyhour_core::types::PresetKind;
use tauri::State;

use crate::app::{AppState, LiveZone};
use crate::errors::AppError;
use crate::services::{ReportQueryParser, SalaryPreviewService};
use crate::types::{Now, PeriodInput, SalaryPreview};

/// The statement for the given period; without one, last month (the default Reports period).
#[tauri::command(rename_all = "snake_case")]
pub fn salary_preview(
    state: State<'_, AppState>,
    zone: State<'_, LiveZone>,
    period: Option<PeriodInput>,
) -> Result<SalaryPreview, AppError> {
    let period = match period {
        Some(input) => ReportQueryParser::period(&input)?,
        None => PeriodPresets::resolve(PresetKind::LastMonth, Now::current(&*zone).today),
    };
    state.with_db(|db| SalaryPreviewService::new(db, &*zone).preview(period))
}
