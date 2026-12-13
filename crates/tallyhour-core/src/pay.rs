use rust_decimal::Decimal;

use crate::calendar::WorkCalendar;
use crate::constants::MINUTES_PER_HOUR;
use crate::required::RequiredHours;
use crate::types::pay::{PayBasis, PayBreakdown};
use crate::types::{CoreError, Currency, PayMode, Period, Ratio, Settings};

/// Salary math: every intermediate is an exact `Ratio`; each money field is
/// rounded once, at the very end.
pub struct PayCalculator;

impl PayCalculator {
    /// Infallible entry point. Panics only on arithmetic overflow; use `try_calculate`
    /// to handle that case. Settings that pass `Settings::validate` (amount at most
    /// `MAX_AMOUNT`, at most `MAX_AMOUNT_DECIMAL_PLACES` decimals) keep every exact
    /// intermediate far inside `i128` for any realistic period and worked time.
    pub fn calculate(
        settings: &Settings,
        required: &RequiredHours,
        period: &Period,
        worked_minutes: i64,
    ) -> PayBreakdown {
        Self::try_calculate(settings, required, period, worked_minutes)
            .expect("pay arithmetic overflowed")
    }

    pub fn try_calculate(
        settings: &Settings,
        required: &RequiredHours,
        period: &Period,
        worked_minutes: i64,
    ) -> Result<PayBreakdown, CoreError> {
        let basis = Self::basis(settings, required, period)?;
        Self::try_settle(settings, &basis, worked_minutes)
    }

    /// The pay statement for `worked_minutes` against an already computed `basis`.
    pub fn try_settle(
        settings: &Settings,
        basis: &PayBasis,
        worked_minutes: i64,
    ) -> Result<PayBreakdown, CoreError> {
        let worked = Ratio::from_int(worked_minutes);
        let difference = worked.checked_sub(basis.required_minutes)?;
        let overtime_minutes = difference.max(Ratio::from_int(0))?;
        let regular = Self::regular_pay(settings, basis, worked)?;
        let factor = settings.overtime.factor();
        let overtime = basis
            .minute_rate
            .checked_mul(overtime_minutes)?
            .checked_mul(Ratio::from_decimal(factor))?;
        let hourly_rate = basis
            .minute_rate
            .checked_mul(Ratio::from_int(MINUTES_PER_HOUR))?;
        let currency = settings.currency;

        Ok(PayBreakdown {
            mode: settings.pay_mode,
            currency,
            worked_minutes,
            required_minutes: basis.required_minutes.to_decimal(),
            difference_minutes: difference.to_decimal(),
            hourly_rate: Self::money(hourly_rate, currency)?,
            regular_pay: Self::money(regular, currency)?,
            overtime_minutes: overtime_minutes.to_decimal(),
            overtime_factor: factor,
            overtime_pay: Self::money(overtime, currency)?,
            total: Self::money(regular.checked_add(overtime)?, currency)?,
        })
    }

    /// The worth of `minutes` at the period's exact rate, rounded once to the currency.
    /// Panics only on arithmetic overflow; see `try_calculate` for the bounds.
    pub fn value_of(
        settings: &Settings,
        required: &RequiredHours,
        period: &Period,
        minutes: i64,
    ) -> Decimal {
        Self::basis(settings, required, period)
            .and_then(|basis| Self::try_value_with(settings, &basis, minutes))
            .expect("pay arithmetic overflowed")
    }

    /// The worth of `minutes` at `basis`'s exact rate, rounded once to the currency.
    pub fn try_value_with(
        settings: &Settings,
        basis: &PayBasis,
        minutes: i64,
    ) -> Result<Decimal, CoreError> {
        let value = basis.minute_rate.checked_mul(Ratio::from_int(minutes))?;
        Self::money(value, settings.currency)
    }

    /// The period's required minutes, salary and per-minute rate: the basis of all pay figures.
    pub fn basis(
        settings: &Settings,
        required: &RequiredHours,
        period: &Period,
    ) -> Result<PayBasis, CoreError> {
        let required_minutes = required.period_minutes_ratio(period);
        let salary = Self::period_salary(settings, period)?;
        let minute_rate = Self::minute_rate(settings, required, salary, required_minutes)?;
        Ok(PayBasis {
            required_minutes,
            salary,
            minute_rate,
        })
    }

    /// Monthly mode: each month's amount scaled by the weekdays inside the period.
    /// Hourly mode has no salary.
    fn period_salary(settings: &Settings, period: &Period) -> Result<Ratio, CoreError> {
        let mut salary = Ratio::from_int(0);
        if settings.pay_mode == PayMode::Hourly {
            return Ok(salary);
        }
        let amount = Ratio::from_decimal(settings.amount);
        for ym in period.months() {
            let weekdays = i64::from(WorkCalendar::weekdays_in(period, ym));
            let month_weekdays = i64::from(WorkCalendar::weekdays_in_month(ym));
            let share = amount
                .checked_mul(Ratio::from_int(weekdays))?
                .checked_div(Ratio::from_int(month_weekdays))?;
            salary = salary.checked_add(share)?;
        }
        Ok(salary)
    }

    /// Pay per worked minute. A monthly period with no required time falls back to the
    /// canonical default hours; a default of 0 yields no rate.
    fn minute_rate(
        settings: &Settings,
        required: &RequiredHours,
        salary: Ratio,
        required_minutes: Ratio,
    ) -> Result<Ratio, CoreError> {
        let minutes_per_hour = Ratio::from_int(MINUTES_PER_HOUR);
        let amount = Ratio::from_decimal(settings.amount);
        match settings.pay_mode {
            PayMode::Hourly => amount.checked_div(minutes_per_hour),
            PayMode::Monthly if !required_minutes.is_zero() => salary.checked_div(required_minutes),
            PayMode::Monthly if required.default_hours() == 0 => Ok(Ratio::from_int(0)),
            PayMode::Monthly => {
                let default_minutes = Ratio::from_int(i64::from(required.default_hours()));
                amount.checked_div(default_minutes.checked_mul(minutes_per_hour)?)
            }
        }
    }

    /// Hourly mode pays worked minutes up to the required time. Monthly mode pays the
    /// salary, minus the missing minutes at the minute rate when deduction is on; with
    /// no required time nothing is missing, so the full salary is paid.
    fn regular_pay(
        settings: &Settings,
        basis: &PayBasis,
        worked: Ratio,
    ) -> Result<Ratio, CoreError> {
        match settings.pay_mode {
            PayMode::Hourly => basis
                .minute_rate
                .checked_mul(worked.min(basis.required_minutes)?),
            PayMode::Monthly if !settings.deduct_missing => Ok(basis.salary),
            PayMode::Monthly => {
                let missing = basis
                    .required_minutes
                    .checked_sub(worked)?
                    .max(Ratio::from_int(0))?;
                basis
                    .salary
                    .checked_sub(basis.minute_rate.checked_mul(missing)?)
            }
        }
    }

    fn money(amount: Ratio, currency: Currency) -> Result<Decimal, CoreError> {
        amount.round_to_decimal(currency.decimals())
    }
}
