use chrono::Duration;

use crate::calendar::WorkCalendar;
use crate::constants::DAYS_PER_WEEK;
use crate::report::grouping::Grouper;
use crate::report::labels::DateLabels;
use crate::types::report::{Group, GroupBy, ReportRow, WeekColumn, WeeklyMatrix, WeeklyRow};
use crate::types::Period;

/// Builds the group-by-week minutes matrix.
pub struct WeeklyBuilder;

impl WeeklyBuilder {
    pub fn build(rows: &[ReportRow], period: &Period, by: GroupBy) -> WeeklyMatrix {
        let columns = Self::columns(period);
        let matrix_rows: Vec<WeeklyRow> = Grouper::group(rows, by)
            .into_iter()
            .map(|group| Self::row(rows, by, &columns, group))
            .collect();
        // Totals come from the rows, not the cells: a multi-tag row fills several cells.
        let totals: Vec<i64> = columns
            .iter()
            .map(|column| Self::column_total(rows, column))
            .collect();
        let total = totals.iter().sum();
        WeeklyMatrix {
            columns,
            rows: matrix_rows,
            totals,
            total,
        }
    }

    fn columns(period: &Period) -> Vec<WeekColumn> {
        let mut columns = Vec::new();
        let mut monday = WorkCalendar::monday_of(period.start);
        while monday <= period.end {
            let start = monday.max(period.start);
            let end = (monday + Duration::days(DAYS_PER_WEEK - 1)).min(period.end);
            columns.push(WeekColumn {
                start,
                end,
                label: DateLabels::range(start, end),
            });
            monday += Duration::days(DAYS_PER_WEEK);
        }
        columns
    }

    fn row(rows: &[ReportRow], by: GroupBy, columns: &[WeekColumn], group: Group) -> WeeklyRow {
        let cells = columns
            .iter()
            .map(|column| Self::cell(rows, by, column, &group))
            .collect();
        WeeklyRow { group, cells }
    }

    fn cell(rows: &[ReportRow], by: GroupBy, column: &WeekColumn, group: &Group) -> i64 {
        rows.iter()
            .filter(|row| Self::in_column(row, column))
            .filter(|row| Grouper::keys(row, by).contains(&group.key))
            .map(|row| row.minutes)
            .sum()
    }

    fn column_total(rows: &[ReportRow], column: &WeekColumn) -> i64 {
        rows.iter()
            .filter(|row| Self::in_column(row, column))
            .map(|row| row.minutes)
            .sum()
    }

    fn in_column(row: &ReportRow, column: &WeekColumn) -> bool {
        column.start <= row.date && row.date <= column.end
    }
}
