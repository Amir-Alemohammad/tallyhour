use tallyhour_core::types::report::GroupBy;
use tallyhour_export::group_names::GroupNames;
use tallyhour_export::types::GroupName;

#[test]
fn group_names_follow_the_group_by() {
    assert_eq!(
        GroupNames::of(GroupBy::Tag),
        GroupName {
            column: "Tag",
            noun: "tag",
            sheet: "Tags"
        }
    );
}
