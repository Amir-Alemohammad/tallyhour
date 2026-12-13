mod support;

use support::Fixture;
use tallyhour_core::types::report::GroupBy;
use tallyhour_export::group_names::GroupNames;
use tallyhour_export::section_plan::SectionPlan;
use tallyhour_export::types::{ExportOptionKey, ExportOptions, GroupName, ReportKind, SectionSet};

#[test]
fn each_kind_locks_its_own_section() {
    let none = ExportOptions {
        salary: false,
        groups: false,
        entries: false,
        signature: false,
    };
    assert_eq!(
        SectionPlan::sections(ReportKind::Salary, &none),
        SectionSet {
            statement: true,
            groups: false,
            weekly: false,
            entries: false,
            signature: false
        }
    );
    assert!(SectionPlan::sections(ReportKind::Summary, &none).groups);
    assert!(SectionPlan::sections(ReportKind::Detailed, &none).entries);
    let weekly = SectionPlan::sections(ReportKind::Weekly, &none);
    assert!(weekly.weekly && !weekly.statement && !weekly.groups);
    assert_eq!(
        [
            ReportKind::Salary,
            ReportKind::Summary,
            ReportKind::Detailed,
            ReportKind::Weekly
        ]
        .map(SectionPlan::locked),
        [
            Some(ExportOptionKey::Salary),
            Some(ExportOptionKey::Groups),
            Some(ExportOptionKey::Entries),
            None
        ]
    );
}

#[test]
fn options_add_sections() {
    let all = Fixture::all_options();
    assert_eq!(
        SectionPlan::sections(ReportKind::Summary, &all),
        SectionSet {
            statement: true,
            groups: true,
            weekly: false,
            entries: true,
            signature: true
        }
    );
    assert_eq!(
        GroupNames::of(GroupBy::Tag),
        GroupName {
            column: "Tag",
            noun: "tag",
            sheet: "Tags"
        }
    );
}
