use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::types::{
    Align, Cell, Column, ExportDocument, ExportOptions, ReportKind, Row, Section, SectionKind,
    Table,
};

use super::Fixture;

/// A statement document with filler rows ahead of the Pay section, to push it down the page.
pub struct PaddedDocument;

impl PaddedDocument {
    pub fn before_pay(rows: usize) -> ExportDocument {
        let fixture = Fixture::spec();
        let options = ExportOptions {
            groups: false,
            entries: false,
            ..Fixture::all_options()
        };
        let mut document = DocumentBuilder::build(&fixture.input(ReportKind::Salary, options));
        let pay = document
            .sections
            .iter()
            .position(|section| section.kind == SectionKind::Pay)
            .expect("a salary statement has a Pay section");
        document.sections.insert(pay, Self::filler(rows));
        document
    }

    /// A weekly report over `minutes` per week with filler rows ahead of its chart.
    pub fn before_chart(rows: usize, minutes: &[i64]) -> ExportDocument {
        let fixture = Fixture::weekly(minutes);
        let mut document =
            DocumentBuilder::build(&fixture.input(ReportKind::Weekly, Fixture::defaults()));
        document.sections.insert(0, Self::filler(rows));
        document
    }

    fn filler(rows: usize) -> Section {
        Section {
            kind: SectionKind::Weekly,
            sheet: "Filler".to_string(),
            print_title: None,
            print_header: false,
            table: Table {
                columns: vec![Column::printed("Filler", Align::Left, 100)],
                rows: (0..rows)
                    .map(|index| Row::normal(vec![Cell::Text(format!("Filler {index}"))]))
                    .collect(),
            },
            print_table: None,
            print_chart: None,
        }
    }
}
