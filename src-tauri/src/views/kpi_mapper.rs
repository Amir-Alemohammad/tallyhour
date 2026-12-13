use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::pay::PayBreakdown;
use tallyhour_core::types::report::Report;
use tallyhour_core::types::{Currency, Overtime, PayMode, Settings};

use super::DisplayText;
use crate::constants::{
    LABEL_EXTRA_HOURS, LABEL_MISSING_HOURS, NOTE_DEDUCTED, NOTE_NOT_DEDUCTED, NOTE_NOT_PAID,
    NOTE_PAID_AT_PREFIX, NOTE_SALARY_HOURLY, NOTE_SALARY_OVERTIME_AT_PREFIX,
    NOTE_SALARY_OVERTIME_UNPAID, SIGN_EXTRA, SIGN_MISSING, WHOLE_PERCENT,
};
use crate::types::{DurationKpi, MoneyKpi, ReportKpis, RequiredNote, StatusTone};

/// Formats a report's figures as the four tiles; every amount and minute comes from the report.
pub struct KpiMapper;

impl KpiMapper {
    pub fn kpis(report: &Report, settings: &Settings, note: RequiredNote) -> ReportKpis {
        let pay = &report.pay;
        let worked = Decimal::from(report.worked_minutes);
        let percent = Self::percent_of_required(worked, pay.required_minutes);
        // Sign, label and tone follow the rounded minutes, so a sub-minute gap never reads "−0h Missing".
        let extra = DisplayText::whole_minutes(pay.difference_minutes) >= 0;
        ReportKpis {
            worked: Self::duration(worked, ""),
            worked_note: Self::worked_note(report, percent),
            progress_percent: percent.map_or(0, |p| p.min(WHOLE_PERCENT)),
            met: worked >= pay.required_minutes,
            required: Self::duration(pay.required_minutes, ""),
            required_note: note,
            difference_label: Self::difference_label(extra).to_string(),
            difference: Self::duration(
                pay.difference_minutes,
                if extra { SIGN_EXTRA } else { SIGN_MISSING },
            ),
            difference_tone: if extra {
                StatusTone::Warn
            } else {
                StatusTone::Danger
            },
            difference_note: Self::difference_note(pay, settings, extra),
            salary: Self::money(pay.total, pay.currency),
            salary_note: Self::salary_note(pay.mode, settings.overtime),
        }
    }

    /// Hours and minutes of the absolute value, under `sign`.
    pub fn duration(minutes: Decimal, sign: &str) -> DurationKpi {
        let whole = DisplayText::whole_minutes(minutes.abs());
        let parts = DurationFormat::parts(whole);
        DurationKpi {
            sign: sign.to_string(),
            hours: MoneyFormat::group_thousands(&parts.hours.to_string()),
            minutes: (parts.minutes != 0).then(|| format!("{:02}", parts.minutes)),
        }
    }

    pub fn money(amount: Decimal, currency: Currency) -> MoneyKpi {
        let symbol = currency.symbol().to_string();
        let (prefix, suffix) = if currency.symbol_after() {
            (String::new(), symbol)
        } else {
            (symbol, String::new())
        };
        MoneyKpi {
            prefix,
            amount: MoneyFormat::number(amount, currency),
            suffix,
        }
    }

    /// Worked time as a whole percent of required; `None` when nothing is required.
    fn percent_of_required(worked: Decimal, required: Decimal) -> Option<u32> {
        if required.is_zero() {
            return None;
        }
        let share = worked * Decimal::from(WHOLE_PERCENT) / required;
        u32::try_from(DisplayText::whole_minutes(share)).ok()
    }

    fn worked_note(report: &Report, percent: Option<u32>) -> String {
        let entries = DisplayText::entries(report.rows.len());
        match percent {
            Some(p) => format!("{entries} · {p}% of required"),
            None => entries,
        }
    }

    fn difference_label(extra: bool) -> &'static str {
        if extra {
            LABEL_EXTRA_HOURS
        } else {
            LABEL_MISSING_HOURS
        }
    }

    fn difference_note(pay: &PayBreakdown, settings: &Settings, extra: bool) -> String {
        if extra {
            return match settings.overtime {
                Overtime::Unpaid => NOTE_NOT_PAID.to_string(),
                factor => format!(
                    "{NOTE_PAID_AT_PREFIX}{}",
                    PayLabels::overtime_factor(factor)
                ),
            };
        }
        let deducted = pay.mode == PayMode::Monthly && settings.deduct_missing;
        (if deducted {
            NOTE_DEDUCTED
        } else {
            NOTE_NOT_DEDUCTED
        })
        .to_string()
    }

    fn salary_note(mode: PayMode, overtime: Overtime) -> String {
        match (mode, overtime) {
            (PayMode::Hourly, _) => NOTE_SALARY_HOURLY.to_string(),
            (PayMode::Monthly, Overtime::Unpaid) => NOTE_SALARY_OVERTIME_UNPAID.to_string(),
            (PayMode::Monthly, factor) => {
                format!(
                    "{NOTE_SALARY_OVERTIME_AT_PREFIX}{}",
                    PayLabels::overtime_factor(factor)
                )
            }
        }
    }
}
