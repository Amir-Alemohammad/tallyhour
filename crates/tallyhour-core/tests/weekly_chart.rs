mod support;

use rust_decimal_macros::dec;
use support::{d, nov, sample_rows};
use tallyhour_core::report::chart::ChartBuilder;
use tallyhour_core::report::weekly::WeeklyBuilder;
use tallyhour_core::required::RequiredHours;
use tallyhour_core::types::report::GroupBy;
use tallyhour_core::types::Period;

#[test]
fn november_week_columns_match_mockup() {
    let m = WeeklyBuilder::build(&sample_rows(), &nov(), GroupBy::Project);
    assert_eq!(
        m.columns
            .iter()
            .map(|c| c.label.as_str())
            .collect::<Vec<_>>(),
        vec![
            "Nov 1",
            "Nov 2–8",
            "Nov 9–15",
            "Nov 16–22",
            "Nov 23–29",
            "Nov 30"
        ]
    );
    assert_eq!(m.total, 210);
    assert_eq!(m.totals.iter().sum::<i64>(), 210);
    assert_eq!(m.rows[0].group.name, "Platform API");
    assert_eq!(m.rows[0].cells, vec![0, 150, 0, 0, 0, 0]);
}

#[test]
fn cross_month_week_label() {
    let p = Period::new(d(2026, 11, 30), d(2026, 12, 6)).unwrap();
    assert_eq!(
        WeeklyBuilder::build(&[], &p, GroupBy::Project).columns[0].label,
        "Nov 30–Dec 6"
    );
}

#[test]
fn tag_grouping_counts_row_in_each_tag() {
    let m = WeeklyBuilder::build(&sample_rows(), &nov(), GroupBy::Tag);
    assert_eq!(m.rows.iter().map(|r| r.cells[1]).sum::<i64>(), 210);
}

#[test]
fn multi_tag_rows_are_counted_once_in_totals() {
    let mut rows = sample_rows();
    rows[0].tag_names = vec!["backend".to_string(), "team".to_string()];
    let m = WeeklyBuilder::build(&rows, &nov(), GroupBy::Tag);
    assert_eq!(m.total, rows.iter().map(|r| r.minutes).sum::<i64>());
    for (i, column) in m.columns.iter().enumerate() {
        let expected: i64 = rows
            .iter()
            .filter(|r| column.start <= r.date && r.date <= column.end)
            .map(|r| r.minutes)
            .sum();
        assert_eq!(m.totals[i], expected, "column {}", column.label);
    }
}

#[test]
fn daily_chart_for_a_month() {
    let c = ChartBuilder::build(
        &sample_rows(),
        &nov(),
        &RequiredHours::new(145, Default::default()),
    );
    assert!(c.daily);
    assert_eq!(c.buckets.len(), 30);
    assert_eq!(c.buckets[2].label, "Nov 3");
    assert_eq!(c.buckets[2].minutes, 150);
    assert!(c.buckets[0].weekend && c.buckets[0].met);
    assert_eq!(
        c.target_line_minutes.round_dp(2),
        (dec!(8700) / dec!(21)).round_dp(2)
    );
    assert_eq!(
        c.max_minutes.round_dp(2),
        (dec!(8700) / dec!(21) * dec!(1.3)).round_dp(2)
    );
}

#[test]
fn monthly_chart_for_long_periods() {
    let year = Period::new(d(2026, 1, 1), d(2026, 12, 31)).unwrap();
    let c = ChartBuilder::build(&[], &year, &RequiredHours::new(145, Default::default()));
    assert!(!c.daily);
    assert_eq!(c.buckets.len(), 12);
    assert_eq!(c.buckets[10].label, "Nov 2026");
    assert_eq!(c.buckets[10].target_minutes, dec!(8700));
    assert_eq!(c.target_line_minutes, dec!(8700));
}

#[test]
fn weekend_only_period_has_zero_target_line() {
    let p = Period::new(d(2026, 11, 7), d(2026, 11, 8)).unwrap();
    let c = ChartBuilder::build(&[], &p, &RequiredHours::new(145, Default::default()));
    assert_eq!(c.target_line_minutes, dec!(0));
    assert_eq!(c.max_minutes, dec!(60));
}
