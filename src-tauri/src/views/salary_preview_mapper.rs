use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::report::Report;
use tallyhour_core::types::Settings;

use crate::types::SalaryPreview;
use tallyhour_core::number_text::NumberText;

/// Turns a settled report into the preview lines; money comes from the report as it is.
pub struct SalaryPreviewMapper;

impl SalaryPreviewMapper {
    pub fn view(report: &Report, settings: &Settings) -> SalaryPreview {
        let pay = &report.pay;
        let money = |amount: Decimal| MoneyFormat::format(amount, pay.currency);
        SalaryPreview {
            period_label: report.period.label(),
            worked: DurationFormat::hm(pay.worked_minutes),
            required: NumberText::hm_rounded(pay.required_minutes),
            hourly_rate: money(pay.hourly_rate),
            regular_label: PayLabels::regular(pay.mode, settings.deduct_missing).to_string(),
            regular_pay: money(pay.regular_pay),
            overtime_hours: NumberText::hm_rounded(pay.overtime_minutes),
            overtime_factor: PayLabels::overtime_factor(settings.overtime).to_string(),
            overtime_pay: money(pay.overtime_pay),
            total: money(pay.total),
        }
    }
}
