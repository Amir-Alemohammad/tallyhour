use tallyhour_core::number_text::NumberText;
use tallyhour_core::types::pay::{PayBreakdown, PayDifference};

use crate::constants::{HOURS_PRINT_TITLE, ROW_REQUIRED, ROW_WORKED, SHEET_SUMMARY};
use crate::document::ItemTable;
use crate::types::{Cell, Row, Section, SectionKind, StatementInput};

/// The hours working: required, worked and the difference between them.
pub struct HoursSection;

impl HoursSection {
    pub fn build(input: &StatementInput) -> Section {
        Section {
            kind: SectionKind::Hours,
            sheet: SHEET_SUMMARY.to_string(),
            print_title: Some(HOURS_PRINT_TITLE.to_string()),
            print_header: false,
            table: ItemTable::of(Self::rows(&input.report.pay)),
            print_table: None,
            print_chart: None,
        }
    }

    fn rows(pay: &PayBreakdown) -> Vec<Row> {
        let difference = PayDifference::of(pay);
        vec![
            ItemTable::row(
                ROW_REQUIRED,
                Cell::Minutes(NumberText::whole_minutes(pay.required_minutes)),
            ),
            ItemTable::row(ROW_WORKED, Cell::Minutes(pay.worked_minutes)),
            ItemTable::row(
                difference.label(),
                Cell::SignedMinutes(difference.signed_minutes()),
            ),
        ]
    }
}
