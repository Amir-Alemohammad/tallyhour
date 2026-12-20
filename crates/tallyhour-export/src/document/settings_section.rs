use tallyhour_core::money::MoneyFormat;
use tallyhour_core::pay_labels::PayLabels;
use tallyhour_core::types::{PayMode, Settings};

use crate::constants::{
    PAY_HOURLY, PAY_MONTHLY, SETTINGS_PRINT_TITLE, SETTING_BASIS, SETTING_DEDUCT, SETTING_OVERTIME,
    SETTING_PAY, SETTING_ROUNDING, SHEET_SUMMARY,
};
use crate::document::ItemTable;
use crate::rounding_text::RoundingText;
use crate::types::{Cell, Row, Section, SectionKind, StatementInput};

/// The pay settings the statement was computed with.
pub struct SettingsSection;

impl SettingsSection {
    pub fn build(input: &StatementInput) -> Section {
        Section {
            kind: SectionKind::Settings,
            sheet: SHEET_SUMMARY.to_string(),
            print_title: Some(SETTINGS_PRINT_TITLE.to_string()),
            print_header: false,
            table: ItemTable::of(Self::rows(input)),
            print_table: None,
            print_chart: None,
        }
    }

    fn rows(input: &StatementInput) -> Vec<Row> {
        let settings = input.settings;
        let mut rows = vec![
            ItemTable::text(SETTING_PAY, Self::pay(settings)),
            ItemTable::text(SETTING_BASIS, &input.required_note),
            ItemTable::text(
                SETTING_OVERTIME,
                PayLabels::overtime_factor(settings.overtime),
            ),
        ];
        if settings.pay_mode == PayMode::Monthly {
            rows.push(ItemTable::row(
                SETTING_DEDUCT,
                Cell::Bool(settings.deduct_missing),
            ));
        }
        rows.push(ItemTable::text(
            SETTING_ROUNDING,
            RoundingText::label(settings.rounding),
        ));
        rows
    }

    fn pay(settings: &Settings) -> String {
        let label = match settings.pay_mode {
            PayMode::Monthly => PAY_MONTHLY,
            PayMode::Hourly => PAY_HOURLY,
        };
        format!(
            "{label}, {}",
            MoneyFormat::format(settings.amount, settings.currency)
        )
    }
}
