use tallyhour_core::types::report::GroupBy;

use crate::types::GroupName;

pub struct GroupNames;

impl GroupNames {
    pub fn of(by: GroupBy) -> GroupName {
        match by {
            GroupBy::Project => Self::name("Project", "project", "Projects"),
            GroupBy::Tag => Self::name("Tag", "tag", "Tags"),
            GroupBy::Day => Self::name("Day", "day", "Days"),
            GroupBy::Description => Self::name("Description", "description", "Descriptions"),
        }
    }

    fn name(column: &'static str, noun: &'static str, sheet: &'static str) -> GroupName {
        GroupName {
            column,
            noun,
            sheet,
        }
    }
}
