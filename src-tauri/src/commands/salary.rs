use tallyhour_core::period::PeriodPresets;
use tallyhour_core::types::PresetKind;
use tallyhour_core::zone::SystemZone;
use tauri::State;

use crate::app::AppState;
use crate::errors::AppError;
use crate::services::SalaryPreviewService;
use crate::types::{Now, SalaryPreview};

/// The statement for last month, the default Reports period.
#[tauri::command(rename_all = "snake_case")]
pub fn salary_preview(state: State<'_, AppState>) -> Result<SalaryPreview, AppError> {
    let period = PeriodPresets::resolve(PresetKind::LastMonth, Now::system().today);
    state.with_db(|db| SalaryPreviewService::new(db, &SystemZone).preview(period))
}
