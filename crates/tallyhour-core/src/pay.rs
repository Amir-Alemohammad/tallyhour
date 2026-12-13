use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::MINUTES_PER_HOUR;
use crate::money::MoneyFormat;
use crate::required::RequiredHours;
use crate::types::pay::PayBreakdown;
use crate::types::{PayMode, Period, Settings};

/// Salary math: one calculation over the whole period, rounded once per money field.
pub struct PayCalculator;

impl PayCalculator {
    pub fn calculate(
        settings: &Settings,
        required: &RequiredHours,
        period: &Period,
        worked_minutes: i64,
    ) -> PayBreakdown {
        let worked = Decimal::from(worked_minutes);
        let required_minutes = required.period_minutes(period);
        let rate = Self::effective_rate(settings, period, required_minutes);
        let regular = Self::regular_pay(settings, period, rate, worked, required_minutes);
        let overtime_minutes = (worked - required_minutes).max(Decimal::ZERO);
        let factor = settings.overtime.factor();
        let overtime = Self::overtime_pay(overtime_minutes, rate, factor);
        let round = |amount| MoneyFormat::round(amount, settings.currency);

        PayBreakdown {
            mode: settings.pay_mode,
            currency: settings.currency,
            worked_minutes,
            required_minutes,
            difference_minutes: worked - required_minutes,
            hourly_rate: round(rate),
            regular_pay: round(regular),
            overtime_minutes,
            overtime_factor: factor,
            overtime_pay: round(overtime),
            total: round(regular + overtime),
        }
    }

    /// Salary for the period: each month's amount scaled by the weekdays inside the period.
    fn monthly_period_salary(settings: &Settings, period: &Period) -> Decimal {
        period
            .months()
            .into_iter()
            .map(|ym| {
                settings.amount * Decimal::from(WorkCalendar::weekdays_in(period, ym))
                    / Decimal::from(WorkCalendar::weekdays_in_month(ym))
            })
            .sum()
    }

    fn effective_rate(settings: &Settings, period: &Period, required_minutes: Decimal) -> Decimal {
        match settings.pay_mode {
            PayMode::Hourly => settings.amount,
            PayMode::Monthly if required_minutes > Decimal::ZERO => {
                Self::monthly_period_salary(settings, period) / Self::hours(required_minutes)
            }
            PayMode::Monthly => settings.amount / Decimal::from(settings.required_hours_default),
        }
    }

    fn regular_pay(
        settings: &Settings,
        period: &Period,
        rate: Decimal,
        worked: Decimal,
        required_minutes: Decimal,
    ) -> Decimal {
        let by_hours = rate * Self::hours(worked.min(required_minutes));
        match settings.pay_mode {
            PayMode::Monthly if !settings.deduct_missing => {
                Self::monthly_period_salary(settings, period)
            }
            _ => by_hours,
        }
    }

    fn overtime_pay(overtime_minutes: Decimal, rate: Decimal, factor: Decimal) -> Decimal {
        Self::hours(overtime_minutes) * rate * factor
    }

    fn hours(minutes: Decimal) -> Decimal {
        minutes / Decimal::from(MINUTES_PER_HOUR)
    }
}
