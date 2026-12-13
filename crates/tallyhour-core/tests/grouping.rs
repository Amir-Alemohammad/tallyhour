mod support;

use rust_decimal_macros::dec;
use support::sample_rows;
use tallyhour_core::report::grouping::Grouper;
use tallyhour_core::types::report::GroupBy;

#[test]
fn groups_by_project_sorted_by_hours() {
    let g = Grouper::group(&sample_rows(), GroupBy::Project);
    assert_eq!(
        g.iter()
            .map(|x| (x.name.as_str(), x.minutes, x.entry_count))
            .collect::<Vec<_>>(),
        vec![
            ("Platform API", 150, 2),
            ("Meetings", 45, 1),
            ("No project", 15, 1)
        ]
    );
    assert_eq!(g[0].share.round_dp(4), (dec!(150) / dec!(210)).round_dp(4));
}

#[test]
fn entry_counts_once_per_tag_and_untagged_go_to_no_tag() {
    let g = Grouper::group(&sample_rows(), GroupBy::Tag);
    assert!(g.iter().any(|x| x.name == "(no tag)"));
    assert_eq!(g.iter().find(|x| x.name == "backend").unwrap().minutes, 150);
}

#[test]
fn day_groups_are_chronological_with_labels() {
    let g = Grouper::group(&sample_rows(), GroupBy::Day);
    assert_eq!(g[0].name, "Tue, Nov 3");
    assert!(g.windows(2).all(|w| w[0].key < w[1].key));
}

#[test]
fn empty_description_gets_placeholder_and_project_subtitle() {
    let g = Grouper::group(&sample_rows(), GroupBy::Description);
    let blank = g.iter().find(|x| x.name == "(no description)").unwrap();
    assert!(blank.subtitle.is_some());
}

#[test]
fn share_is_zero_for_no_rows() {
    assert!(Grouper::group(&[], GroupBy::Project).is_empty());
}

#[test]
fn multi_tag_row_counts_once_in_total_share() {
    let mut rows = sample_rows();
    rows[0].tag_names.push("team".to_string());
    let g = Grouper::group(&rows, GroupBy::Tag);
    let team = g.iter().find(|x| x.name == "team").unwrap();
    assert_eq!(team.minutes, 135);
    assert_eq!(team.share.round_dp(4), (dec!(135) / dec!(210)).round_dp(4));
}
