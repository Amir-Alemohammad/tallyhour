use tallyhour_core::types::report::GroupBy;

use crate::constants::{
    DAY_COLUMN, DAY_NOUN, DAY_SHEET, DESCRIPTION_COLUMN, DESCRIPTION_NOUN, DESCRIPTION_SHEET,
    PROJECT_COLUMN, PROJECT_NOUN, PROJECT_SHEET, TAG_COLUMN, TAG_NOUN, TAG_SHEET,
};
use crate::types::GroupName;

pub struct GroupNames;

impl GroupNames {
    pub fn of(by: GroupBy) -> GroupName {
        match by {
            GroupBy::Project => Self::name(PROJECT_COLUMN, PROJECT_NOUN, PROJECT_SHEET),
            GroupBy::Tag => Self::name(TAG_COLUMN, TAG_NOUN, TAG_SHEET),
            GroupBy::Day => Self::name(DAY_COLUMN, DAY_NOUN, DAY_SHEET),
            GroupBy::Description => {
                Self::name(DESCRIPTION_COLUMN, DESCRIPTION_NOUN, DESCRIPTION_SHEET)
            }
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
