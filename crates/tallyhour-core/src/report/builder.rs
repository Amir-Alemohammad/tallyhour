use rust_decimal::Decimal;

use crate::pay::PayCalculator;
use crate::report::chart::ChartBuilder;
use crate::report::grouping::Grouper;
use crate::report::rows::ReportRows;
use crate::report::weekly::WeeklyBuilder;
use crate::types::pay::PayBasis;
use crate::types::report::{Group, Report, ReportInput};
use crate::types::CoreError;

/// Assembles rows, pay, groups, weekly matrix and chart into one `Report`.
pub struct ReportBuilder;

impl ReportBuilder {
    /// Like `try_build`, but panics on invalid settings or pay arithmetic overflow.
    /// Callers holding settings that passed `Settings::validate` get a report for any
    /// realistic period; use `try_build` to receive those failures as errors.
    pub fn build(input: &ReportInput) -> Report {
        Self::try_build(input).expect("report settings are valid and pay arithmetic fits")
    }

    /// Salary follows the filters: worked minutes are filtered, required time is not.
    /// Fails with `InvalidSettings` when the settings do not validate, and with
    /// `ArithmeticOverflow` when the pay arithmetic leaves `i128`.
    pub fn try_build(input: &ReportInput) -> Result<Report, CoreError> {
        input.settings.validate()?;
        let rows = ReportRows::build(
            input.entries,
            input.projects,
            input.tags,
            &input.period,
            &input.filter,
            input.settings.rounding,
            input.zone,
        );
        let worked_minutes: i64 = rows.iter().map(|row| row.minutes).sum();
        let basis = PayCalculator::basis(input.settings, input.required, &input.period)?;
        let pay = PayCalculator::try_settle(input.settings, &basis, worked_minutes)?;
        let worked_value = PayCalculator::try_value_with(input.settings, &basis, worked_minutes)?;
        let groups = Grouper::group(&rows, input.group_by);
        let group_values = Self::group_values(input, &basis, &groups)?;
        let weekly = WeeklyBuilder::build(&rows, &input.period, input.group_by);
        let chart = ChartBuilder::build(&rows, &input.period, input.required);
        Ok(Report {
            period: input.period,
            filter: input.filter,
            group_by: input.group_by,
            rows,
            worked_minutes,
            worked_value,
            pay,
            groups,
            group_values,
            weekly,
            chart,
        })
    }

    fn group_values(
        input: &ReportInput,
        basis: &PayBasis,
        groups: &[Group],
    ) -> Result<Vec<Decimal>, CoreError> {
        groups
            .iter()
            .map(|group| PayCalculator::try_value_with(input.settings, basis, group.minutes))
            .collect()
    }
}
