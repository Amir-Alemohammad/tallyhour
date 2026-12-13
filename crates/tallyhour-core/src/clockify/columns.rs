use crate::constants::{
    CLOCKIFY_HEADER_BILLABLE, CLOCKIFY_HEADER_DESCRIPTION, CLOCKIFY_HEADER_END_DATE,
    CLOCKIFY_HEADER_END_TIME, CLOCKIFY_HEADER_PROJECT, CLOCKIFY_HEADER_START_DATE,
    CLOCKIFY_HEADER_START_TIME, CLOCKIFY_HEADER_TAGS,
};
use crate::types::clockify::ClockifyColumn;

impl ClockifyColumn {
    /// Every column, in the order a missing required one is reported.
    pub const ALL: [ClockifyColumn; 8] = [
        ClockifyColumn::Project,
        ClockifyColumn::Description,
        ClockifyColumn::Tags,
        ClockifyColumn::Billable,
        ClockifyColumn::StartDate,
        ClockifyColumn::StartTime,
        ClockifyColumn::EndDate,
        ClockifyColumn::EndTime,
    ];

    pub fn header(&self) -> &'static str {
        match self {
            Self::Project => CLOCKIFY_HEADER_PROJECT,
            Self::Description => CLOCKIFY_HEADER_DESCRIPTION,
            Self::Tags => CLOCKIFY_HEADER_TAGS,
            Self::Billable => CLOCKIFY_HEADER_BILLABLE,
            Self::StartDate => CLOCKIFY_HEADER_START_DATE,
            Self::StartTime => CLOCKIFY_HEADER_START_TIME,
            Self::EndDate => CLOCKIFY_HEADER_END_DATE,
            Self::EndTime => CLOCKIFY_HEADER_END_TIME,
        }
    }

    pub fn required(&self) -> bool {
        matches!(
            self,
            Self::StartDate | Self::StartTime | Self::EndDate | Self::EndTime
        )
    }
}
