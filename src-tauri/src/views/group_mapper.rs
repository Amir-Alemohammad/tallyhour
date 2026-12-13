use rust_decimal::Decimal;
use tallyhour_core::duration::DurationFormat;
use tallyhour_core::money::MoneyFormat;
use tallyhour_core::number_text::NumberText;
use tallyhour_core::types::report::Group;
use tallyhour_core::types::Currency;

use super::{DisplayText, GroupColors};
use crate::constants::SUBTITLE_SEPARATOR;
use crate::types::GroupView;

/// Formats grouped report lines for the summary table.
pub struct GroupMapper;

impl GroupMapper {
    /// One row per group; `values` runs parallel to `groups`.
    pub fn rows(groups: &[Group], values: &[Decimal], currency: Currency) -> Vec<GroupView> {
        debug_assert_eq!(groups.len(), values.len(), "a value for every group");
        groups
            .iter()
            .zip(values)
            .enumerate()
            .map(|(index, (group, value))| GroupView {
                key: group.key.clone(),
                name: group.name.clone(),
                color: GroupColors::of(group, index),
                sub: Self::sub(group),
                hours: DurationFormat::hm(group.minutes),
                share: format!("{}%", NumberText::percent(group.share, Decimal::ONE)),
                value: MoneyFormat::format(*value, currency),
            })
            .collect()
    }

    fn sub(group: &Group) -> String {
        let entries = DisplayText::entries(group.entry_count as usize);
        match &group.subtitle {
            Some(subtitle) => format!("{subtitle}{SUBTITLE_SEPARATOR}{entries}"),
            None => entries,
        }
    }
}
