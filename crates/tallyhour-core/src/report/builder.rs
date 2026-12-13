use crate::pay::PayCalculator;
use crate::report::chart::ChartBuilder;
use crate::report::grouping::Grouper;
use crate::report::rows::ReportRows;
use crate::report::weekly::WeeklyBuilder;
use crate::types::report::{Report, ReportInput};

/// Assembles rows, pay, groups, weekly matrix and chart into one `Report`.
pub struct ReportBuilder;

impl ReportBuilder {
    /// Salary follows the filters: worked minutes are filtered, required time is not.
    /// Settings amounts are validated to at most 4 decimal places, so the pay
    /// arithmetic cannot overflow and this never fails.
    pub fn build(input: &ReportInput) -> Report {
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
        let pay = PayCalculator::calculate(
            input.settings,
            input.required,
            &input.period,
            worked_minutes,
        );
        let groups = Grouper::group(&rows, input.group_by);
        let group_values = groups
            .iter()
            .map(|group| {
                PayCalculator::value_of(
                    input.settings,
                    input.required,
                    &input.period,
                    group.minutes,
                )
            })
            .collect();
        let weekly = WeeklyBuilder::build(&rows, &input.period, input.group_by);
        let chart = ChartBuilder::build(&rows, &input.period, input.required);
        Report {
            period: input.period,
            filter: input.filter,
            group_by: input.group_by,
            rows,
            worked_minutes,
            pay,
            groups,
            group_values,
            weekly,
            chart,
        }
    }
}
