use tallyhour_core::types::report::WeeklyMatrix;

use crate::constants::{
    CHART_MAX_BARS, COLUMN_HOURS, COLUMN_WEEK, SHEET_WEEKLY, TOTAL_LABEL, WEEKLY_CHART_PRINT_TITLE,
    WEEK_HOURS_PRINT_WIDTH, WEEK_PRINT_WIDTH,
};
use crate::group_names::GroupNames;
use crate::types::{
    Align, Cell, Column, Row, Section, SectionKind, StatementInput, Table, WeekBar, WeekChart,
};

/// Minutes per group and week, plus the printed list of weeks.
pub struct WeeklySection;

impl WeeklySection {
    pub fn build(input: &StatementInput) -> Section {
        let weekly = &input.report.weekly;
        let group_column = GroupNames::of(input.report.group_by).column;
        let print_chart = Self::chart(weekly);
        Section {
            kind: SectionKind::Weekly,
            sheet: SHEET_WEEKLY.to_string(),
            print_title: print_chart
                .as_ref()
                .map(|_| WEEKLY_CHART_PRINT_TITLE.to_string()),
            print_header: true,
            table: Self::matrix(weekly, group_column),
            print_table: Some(Self::week_list(weekly)),
            print_chart,
        }
    }

    fn matrix(weekly: &WeeklyMatrix, group_column: &str) -> Table {
        let mut columns = vec![Column::hidden(group_column, Align::Left)];
        columns.extend(
            weekly
                .columns
                .iter()
                .map(|week| Column::hidden(&week.label, Align::Right)),
        );
        columns.push(Column::hidden(TOTAL_LABEL, Align::Right));
        let mut rows: Vec<Row> = weekly
            .rows
            .iter()
            .map(|row| Self::matrix_row(&row.group.name, &row.cells, row.group.minutes, false))
            .collect();
        rows.push(Self::matrix_row(
            TOTAL_LABEL,
            &weekly.totals,
            weekly.total,
            true,
        ));
        Table { columns, rows }
    }

    fn matrix_row(name: &str, minutes: &[i64], total: i64, is_total: bool) -> Row {
        let mut cells = vec![Cell::Text(name.to_string())];
        cells.extend(minutes.iter().map(|&value| Cell::Minutes(value)));
        cells.push(Cell::Minutes(total));
        if is_total {
            Row::total(cells)
        } else {
            Row::normal(cells)
        }
    }

    /// One bar per week; none when there are no weeks or too many to read as bars.
    fn chart(weekly: &WeeklyMatrix) -> Option<WeekChart> {
        if weekly.columns.is_empty() || weekly.columns.len() > CHART_MAX_BARS {
            return None;
        }
        let bars = weekly
            .columns
            .iter()
            .zip(&weekly.totals)
            .map(|(week, &minutes)| WeekBar {
                label: week.label.clone(),
                minutes,
            })
            .collect();
        Some(WeekChart {
            bars,
            total_minutes: weekly.total,
        })
    }

    fn week_list(weekly: &WeeklyMatrix) -> Table {
        let mut rows: Vec<Row> = weekly
            .columns
            .iter()
            .zip(&weekly.totals)
            .map(|(week, &minutes)| {
                Row::normal(vec![Cell::Text(week.label.clone()), Cell::Minutes(minutes)])
            })
            .collect();
        rows.push(Row::total(vec![
            Cell::Text(TOTAL_LABEL.to_string()),
            Cell::Minutes(weekly.total),
        ]));
        Table {
            columns: vec![
                Column::printed(COLUMN_WEEK, Align::Left, WEEK_PRINT_WIDTH),
                Column::printed(COLUMN_HOURS, Align::Right, WEEK_HOURS_PRINT_WIDTH),
            ],
            rows,
        }
    }
}
