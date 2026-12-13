use tallyhour_core::number_text::NumberText;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::pay::{PayBreakdown, PayDifference};

use crate::constants::{
    OVERTIME_PAY_LABEL, OVERTIME_TIMES, ROW_RATE, ROW_REQUIRED, ROW_TOTAL, ROW_WORKED,
    SHEET_SUMMARY,
};
use crate::document::ItemTable;
use crate::types::{Cell, Row, Section, SectionKind, StatementInput};

/// The salary working: every figure of the pay statement with its label.
pub struct StatementSection;

impl StatementSection {
    pub fn build(input: &StatementInput) -> Section {
        let pay = &input.report.pay;
        Section {
            kind: SectionKind::Statement,
            sheet: SHEET_SUMMARY.to_string(),
            print_title: None,
            print_header: false,
            table: ItemTable::of(Self::rows(input, pay)),
            print_table: None,
        }
    }

    fn rows(input: &StatementInput, pay: &PayBreakdown) -> Vec<Row> {
        let money = |amount| Cell::Money(amount, pay.currency);
        let difference = PayDifference::of(pay);
        vec![
            ItemTable::row(
                ROW_REQUIRED,
                Cell::Minutes(NumberText::whole_minutes(pay.required_minutes)),
            ),
            ItemTable::row(ROW_WORKED, Cell::Minutes(pay.worked_minutes)),
            ItemTable::row(difference.label(), Self::signed(&difference)),
            ItemTable::row(ROW_RATE, money(pay.hourly_rate)),
            ItemTable::row(
                PayLabels::regular(pay.mode, input.settings.deduct_missing),
                money(pay.regular_pay),
            ),
            ItemTable::row(&Self::overtime_label(input, pay), money(pay.overtime_pay)),
            ItemTable::strong(ROW_TOTAL, money(pay.total)),
        ]
    }

    fn signed(difference: &PayDifference) -> Cell {
        let minutes = if difference.extra {
            difference.minutes
        } else {
            -difference.minutes
        };
        Cell::SignedMinutes(minutes)
    }

    fn overtime_label(input: &StatementInput, pay: &PayBreakdown) -> String {
        format!(
            "{OVERTIME_PAY_LABEL} ({} {OVERTIME_TIMES} {})",
            NumberText::hm_rounded(pay.overtime_minutes),
            PayLabels::overtime_factor(input.settings.overtime)
        )
    }
}
