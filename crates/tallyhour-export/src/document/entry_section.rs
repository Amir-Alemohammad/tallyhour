use chrono::Timelike;
use tallyhour_core::types::report::ReportRow;

use crate::constants::{
    COLUMN_BILLABLE, COLUMN_DATE, COLUMN_DECIMAL_HOURS, COLUMN_DESCRIPTION, COLUMN_DURATION,
    COLUMN_END, COLUMN_PROJECT, COLUMN_START, COLUMN_TAGS, DATE_PRINT_WIDTH,
    DESCRIPTION_PRINT_WIDTH, DURATION_PRINT_WIDTH, MINUTES_PER_DAY, PROJECT_PRINT_WIDTH,
    SHEET_ENTRIES, TAG_SEPARATOR, TOTAL_LABEL,
};
use crate::export_rows::ExportRows;
use crate::types::{Align, Cell, Column, Row, Section, SectionKind, StatementInput, Table};

/// Every time entry, oldest first: the full table, and a four-column print layout.
pub struct EntrySection;

impl EntrySection {
    pub fn build(input: &StatementInput) -> Section {
        let entries = ExportRows::oldest_first(input.report);
        let minutes: i64 = entries.iter().map(|row| row.minutes).sum();
        Section {
            kind: SectionKind::Entries,
            sheet: SHEET_ENTRIES.to_string(),
            print_title: None,
            print_header: true,
            table: Self::table(&entries, minutes),
            print_table: Some(Self::print_table(&entries, minutes)),
        }
    }

    fn table(entries: &[&ReportRow], minutes: i64) -> Table {
        let mut rows: Vec<Row> = entries.iter().map(|row| Self::row(row)).collect();
        rows.push(Self::total_row(minutes));
        Table {
            columns: vec![
                Column::hidden(COLUMN_DATE, Align::Left),
                Column::hidden(COLUMN_START, Align::Right),
                Column::hidden(COLUMN_END, Align::Right),
                Column::hidden(COLUMN_DURATION, Align::Right),
                Column::hidden(COLUMN_DECIMAL_HOURS, Align::Right),
                Column::hidden(COLUMN_PROJECT, Align::Left),
                Column::hidden(COLUMN_DESCRIPTION, Align::Left),
                Column::hidden(COLUMN_TAGS, Align::Left),
                Column::hidden(COLUMN_BILLABLE, Align::Left),
            ],
            rows,
        }
    }

    fn row(entry: &ReportRow) -> Row {
        Row::normal(vec![
            Cell::Date(entry.date),
            Cell::Time(entry.start),
            Self::end_cell(entry),
            Cell::Minutes(entry.minutes),
            Cell::DecimalHours(entry.minutes),
            Cell::Text(entry.project_name.clone()),
            Cell::Text(entry.description.clone()),
            Cell::Text(entry.tag_names.join(TAG_SEPARATOR)),
            Cell::Bool(entry.billable),
        ])
    }

    /// A plain time, or the time marked with the days after the start date it falls on.
    fn end_cell(entry: &ReportRow) -> Cell {
        let start_minutes = i64::from(entry.start.num_seconds_from_midnight() / 60);
        match (start_minutes + entry.minutes) / MINUTES_PER_DAY {
            0 => Cell::Time(entry.end),
            days => Cell::EndTime(entry.end, days as u32),
        }
    }

    fn total_row(minutes: i64) -> Row {
        Row::total(vec![
            Cell::Text(TOTAL_LABEL.to_string()),
            Self::blank(),
            Self::blank(),
            Cell::Minutes(minutes),
            Cell::DecimalHours(minutes),
            Self::blank(),
            Self::blank(),
            Self::blank(),
            Self::blank(),
        ])
    }

    /// Date, Description, Project, Duration: the order the print layout reads in.
    fn print_table(entries: &[&ReportRow], minutes: i64) -> Table {
        let mut rows: Vec<Row> = entries
            .iter()
            .map(|entry| {
                Row::normal(vec![
                    Cell::Date(entry.date),
                    Cell::Text(entry.description.clone()),
                    Cell::Text(entry.project_name.clone()),
                    Cell::Minutes(entry.minutes),
                ])
            })
            .collect();
        rows.push(Row::total(vec![
            Cell::Text(TOTAL_LABEL.to_string()),
            Self::blank(),
            Self::blank(),
            Cell::Minutes(minutes),
        ]));
        Table {
            columns: vec![
                Column::printed(COLUMN_DATE, Align::Left, DATE_PRINT_WIDTH),
                Column::printed(COLUMN_DESCRIPTION, Align::Left, DESCRIPTION_PRINT_WIDTH),
                Column::printed(COLUMN_PROJECT, Align::Left, PROJECT_PRINT_WIDTH),
                Column::printed(COLUMN_DURATION, Align::Right, DURATION_PRINT_WIDTH),
            ],
            rows,
        }
    }

    fn blank() -> Cell {
        Cell::Text(String::new())
    }
}
