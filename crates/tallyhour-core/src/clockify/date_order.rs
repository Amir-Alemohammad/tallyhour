use super::values::ClockifyValues;
use crate::types::clockify::{ClockifyTable, DateDetection, DateOrder};
use crate::types::clockify_error::ClockifyError;

/// Which orders a date is evidence for; a date impossible in every order is none.
#[derive(Default)]
struct Evidence {
    year_first: bool,
    day_first: bool,
    month_first: bool,
}

impl Evidence {
    fn add(&mut self, text: &str) {
        let day = ClockifyValues::date(text, DateOrder::DayFirst);
        let month = ClockifyValues::date(text, DateOrder::MonthFirst);
        if ClockifyValues::date(text, DateOrder::YearFirst).is_some() {
            self.year_first = true;
        }
        match (day, month) {
            (Some(_), None) => self.day_first = true,
            (None, Some(_)) => self.month_first = true,
            _ => {}
        }
    }

    /// Whether a date fits an order other than year first, even if it does not settle which.
    fn other_than_year_first(text: &str) -> bool {
        [DateOrder::DayFirst, DateOrder::MonthFirst]
            .into_iter()
            .any(|order| ClockifyValues::date(text, order).is_some())
    }
}

/// Decides the date order of a file from its dates.
pub struct DateOrderDetector;

impl DateOrderDetector {
    pub fn detect(table: &ClockifyTable) -> Result<DateDetection, ClockifyError> {
        let dates: Vec<&str> = table
            .records
            .iter()
            .flat_map(|record| [record.start_date.as_str(), record.end_date.as_str()])
            .filter(|text| !text.is_empty())
            .collect();
        let mut evidence = Evidence::default();
        dates.iter().for_each(|text| evidence.add(text));
        let has_other = dates
            .iter()
            .any(|text| Evidence::other_than_year_first(text));
        if (evidence.year_first && has_other) || (evidence.day_first && evidence.month_first) {
            return Err(ClockifyError::MixedDateOrders);
        }
        Ok(
            match (
                evidence.year_first,
                evidence.day_first,
                evidence.month_first,
            ) {
                (true, _, _) => DateDetection::Known(DateOrder::YearFirst),
                (_, true, _) => DateDetection::Known(DateOrder::DayFirst),
                (_, _, true) => DateDetection::Known(DateOrder::MonthFirst),
                _ => DateDetection::Ambiguous,
            },
        )
    }
}
