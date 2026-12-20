use tallyhour_core::number_text::NumberText;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::pay::PayBreakdown;

use crate::constants::{
    OVERTIME_PAY_LABEL, OVERTIME_TIMES, PAY_PRINT_TITLE, ROW_RATE, ROW_TOTAL, SHEET_SUMMARY,
};
use crate::document::ItemTable;
use crate::types::{Cell, Row, Section, SectionKind, StatementInput};

/// The pay working: rate, regular and overtime pay, and the salary due.
pub struct PaySection;

impl PaySection {
    pub fn build(input: &StatementInput) -> Section {
        Section {
            kind: SectionKind::Pay,
            sheet: SHEET_SUMMARY.to_string(),
            print_title: Some(PAY_PRINT_TITLE.to_string()),
            print_header: false,
            table: ItemTable::of(Self::rows(input, &input.report.pay)),
            print_table: None,
            print_chart: None,
        }
    }

    fn rows(input: &StatementInput, pay: &PayBreakdown) -> Vec<Row> {
        let money = |amount| Cell::Money(amount, pay.currency);
        vec![
            ItemTable::row(ROW_RATE, money(pay.hourly_rate)),
            ItemTable::row(
                PayLabels::regular(pay.mode, input.settings.deduct_missing),
                money(pay.regular_pay),
            ),
            ItemTable::row(&Self::overtime_label(input, pay), money(pay.overtime_pay)),
            ItemTable::due(ROW_TOTAL, money(pay.total)),
        ]
    }

    fn overtime_label(input: &StatementInput, pay: &PayBreakdown) -> String {
        format!(
            "{OVERTIME_PAY_LABEL} ({} {OVERTIME_TIMES} {})",
            NumberText::hours_minutes_rounded(pay.overtime_minutes),
            PayLabels::overtime_factor(input.settings.overtime)
        )
    }
}
