use crate::constants::{
    ROW_CURRENCY, ROW_EMPLOYEE, ROW_FILTERS, ROW_MANAGER, ROW_PERIOD, ROW_TIME_ZONE,
};
use crate::document::ItemTable;
use crate::types::{Row, StatementInput};

/// The header facts as `Item` / `Value` rows (CSV statement and the XLSX summary sheet).
pub struct InfoRows;

impl InfoRows {
    pub fn rows(input: &StatementInput, filters: Option<&str>) -> Vec<Row> {
        let mut rows = vec![
            ItemTable::text(ROW_EMPLOYEE, &input.settings.your_name),
            ItemTable::text(ROW_MANAGER, &input.settings.manager_name),
            ItemTable::text(ROW_PERIOD, input.report.period.label()),
            ItemTable::text(ROW_TIME_ZONE, &input.zone_label),
        ];
        if let Some(filters) = filters {
            rows.push(ItemTable::text(ROW_FILTERS, filters));
        }
        rows.push(ItemTable::text(
            ROW_CURRENCY,
            input.settings.currency.code(),
        ));
        rows
    }
}
