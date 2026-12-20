use crate::constants::{
    COLUMN_DECIMAL_HOURS, COLUMN_ENTRIES, COLUMN_HOURS, COLUMN_SHARE, GROUP_HOURS_PRINT_WIDTH,
    GROUP_NAME_PRINT_WIDTH, GROUP_SHARE_PRINT_WIDTH, TOTAL_LABEL,
};
use crate::group_names::GroupNames;
use crate::types::{Align, Cell, Column, Row, Section, SectionKind, StatementInput, Table};
use rust_decimal::Decimal;
use tallyhour_core::types::report::{Group, Report};

/// Hours per project, tag, day or description, with each share and a total.
pub struct GroupSection;

impl GroupSection {
    pub fn build(input: &StatementInput) -> Section {
        let report = input.report;
        let name = GroupNames::of(report.group_by);
        Section {
            kind: SectionKind::Groups,
            sheet: name.sheet.to_string(),
            print_title: None,
            print_header: true,
            table: Table {
                columns: Self::columns(name.column),
                rows: Self::rows(report),
            },
            print_table: None,
            print_chart: None,
        }
    }

    fn columns(name: &str) -> Vec<Column> {
        vec![
            Column::printed(name, Align::Left, GROUP_NAME_PRINT_WIDTH),
            Column::hidden(COLUMN_ENTRIES, Align::Right),
            Column::printed(COLUMN_HOURS, Align::Right, GROUP_HOURS_PRINT_WIDTH),
            Column::hidden(COLUMN_DECIMAL_HOURS, Align::Right),
            Column::printed(COLUMN_SHARE, Align::Right, GROUP_SHARE_PRINT_WIDTH),
        ]
    }

    fn rows(report: &Report) -> Vec<Row> {
        let mut rows: Vec<Row> = report.groups.iter().map(Self::row).collect();
        rows.push(Self::total(report));
        rows
    }

    fn row(group: &Group) -> Row {
        Row::normal(vec![
            Cell::Text(group.name.clone()),
            Cell::Count(group.entry_count),
            Cell::Minutes(group.minutes),
            Cell::DecimalHours(group.minutes),
            Cell::Share(group.share),
        ])
    }

    fn total(report: &Report) -> Row {
        Row::total(vec![
            Cell::Text(TOTAL_LABEL.to_string()),
            Cell::Count(report.rows.len() as u32),
            Cell::Minutes(report.worked_minutes),
            Cell::DecimalHours(report.worked_minutes),
            Cell::Share(Decimal::ONE),
        ])
    }
}
