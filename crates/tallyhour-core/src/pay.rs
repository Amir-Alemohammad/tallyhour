use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::MINUTES_PER_HOUR;
use crate::money::MoneyFormat;
use crate::required::RequiredHours;
use crate::types::pay::{PayBasis, PayBreakdown};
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
        let salary = Self::period_salary(settings, period);
        let basis = Self::basis(settings, required, salary, required_minutes);
        let regular = Self::regular_pay(settings, &basis, salary, worked, required_minutes);
        let overtime_minutes = (worked - required_minutes).max(Decimal::ZERO);
        let factor = settings.overtime.factor();
        let overtime = basis.amount_for(overtime_minutes) * factor;
        let round = |amount| MoneyFormat::round(amount, settings.currency);

        PayBreakdown {
            mode: settings.pay_mode,
            currency: settings.currency,
            worked_minutes,
            required_minutes,
            difference_minutes: worked - required_minutes,
            hourly_rate: round(basis.hourly_rate(Decimal::from(MINUTES_PER_HOUR))),
            regular_pay: round(regular),
            overtime_minutes,
            overtime_factor: factor,
            overtime_pay: round(overtime),
            total: round(regular + overtime),
        }
    }

    /// Monthly mode: each month's amount scaled by the weekdays inside the period.
    /// Hourly mode has no salary.
    fn period_salary(settings: &Settings, period: &Period) -> Decimal {
        if settings.pay_mode == PayMode::Hourly {
            return Decimal::ZERO;
        }
        period
            .months()
            .into_iter()
            .map(|ym| {
                settings.amount * Decimal::from(WorkCalendar::weekdays_in(period, ym))
                    / Decimal::from(WorkCalendar::weekdays_in_month(ym))
            })
            .sum()
    }

    fn basis(
        settings: &Settings,
        required: &RequiredHours,
        salary: Decimal,
        required_minutes: Decimal,
    ) -> PayBasis {
        let minutes_per_hour = Decimal::from(MINUTES_PER_HOUR);
        match settings.pay_mode {
            PayMode::Hourly => PayBasis {
                numerator: settings.amount,
                denominator: minutes_per_hour,
            },
            PayMode::Monthly if required_minutes > Decimal::ZERO => PayBasis {
                numerator: salary,
                denominator: required_minutes,
            },
            PayMode::Monthly => PayBasis {
                numerator: settings.amount,
                denominator: Decimal::from(required.default_hours()) * minutes_per_hour,
            },
        }
    }

    fn regular_pay(
        settings: &Settings,
        basis: &PayBasis,
        salary: Decimal,
        worked: Decimal,
        required_minutes: Decimal,
    ) -> Decimal {
        if settings.pay_mode == PayMode::Monthly && !settings.deduct_missing {
            return salary;
        }
        basis.amount_for(worked.min(required_minutes))
    }
}
