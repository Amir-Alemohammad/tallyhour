mod support;

use rust_decimal_macros::dec;
use support::{bucket, column, group};
use tallyhour_core::types::report::{ChartBucket, ChartSeries, WeeklyMatrix, WeeklyRow};
use tallyhour_core::types::Currency;
use tallyhour_lib::types::{StatusTone, WeeklyCellView};
use tallyhour_lib::views::{ChartMapper, GroupMapper, WeeklyMapper};

#[test]
fn daily_chart_bars_target_and_tones() {
    let chart = ChartSeries {
        daily: true,
        target_line_minutes: dec!(400),
        max_minutes: dec!(520),
        buckets: vec![
            bucket("Nov 2", 480, dec!(400), false),
            bucket("Nov 3", 200, dec!(400), false),
            bucket("Nov 7", 0, dec!(0), true),
        ],
    };
    let v = ChartMapper::view(&chart);
    assert_eq!(
        (
            v.title.as_str(),
            v.target.as_str(),
            v.target_percent.as_str()
        ),
        ("Hours per day", "6:40", "76.9")
    );
    let heights: Vec<&str> = v.bars.iter().map(|b| b.height_percent.as_str()).collect();
    assert_eq!(heights, ["92.3", "38.5", "0.0"]);
    assert_eq!(
        v.bars.iter().map(|b| b.tone).collect::<Vec<_>>(),
        [StatusTone::Ok, StatusTone::Warn, StatusTone::Ok]
    );
    assert_eq!(v.bars[1].tip, "Nov 3: 3:20");
    assert_eq!(v.ticks, ["Nov 2", "Nov 3", "Nov 7"]);
}

#[test]
fn thirty_days_get_five_ticks_and_long_periods_are_monthly() {
    let days: Vec<ChartBucket> = (1..=30)
        .map(|n| bucket(&format!("Nov {n}"), 0, dec!(0), false))
        .collect();
    let v = ChartMapper::view(&ChartSeries {
        daily: true,
        buckets: days,
        target_line_minutes: dec!(0),
        max_minutes: dec!(60),
    });
    assert_eq!(v.ticks, ["Nov 1", "Nov 8", "Nov 15", "Nov 22", "Nov 29"]);
    let months = ChartSeries {
        daily: false,
        buckets: vec![bucket("Jan 2026", 0, dec!(0), false)],
        target_line_minutes: dec!(8700),
        max_minutes: dec!(11310),
    };
    assert_eq!(ChartMapper::view(&months).title, "Hours per month");
}

#[test]
fn groups_carry_share_value_sub_and_palette_fallback() {
    let groups = vec![
        group(
            "1",
            "Platform API",
            Some("#4C8DFF"),
            None,
            4115,
            27,
            dec!(4115) / dec!(9045),
        ),
        group(
            "backend",
            "backend",
            None,
            None,
            30,
            1,
            dec!(30) / dec!(9045),
        ),
        group(
            "Spec",
            "Spec",
            Some("#4C8DFF"),
            Some("Platform API"),
            60,
            3,
            dec!(60) / dec!(9045),
        ),
    ];
    let rows = GroupMapper::rows(
        &groups,
        &[dec!(1229.77), dec!(8.97), dec!(17.93)],
        Currency::Usd,
    );
    assert_eq!(
        (
            rows[0].hours.as_str(),
            rows[0].share.as_str(),
            rows[0].value.as_str(),
            rows[0].sub.as_str()
        ),
        ("68:35", "45.5%", "$1,229.77", "27 entries")
    );
    assert_eq!(
        (rows[1].color.as_str(), rows[1].sub.as_str()),
        ("#F28C38", "1 entry")
    );
    assert_eq!(rows[2].sub, "Platform API · 3 entries");
}

#[test]
fn weekly_cells_totals_and_muted_zeros() {
    let matrix = WeeklyMatrix {
        columns: vec![column("Nov 2–8"), column("Nov 9–15")],
        rows: vec![WeeklyRow {
            group: group("1", "Platform API", Some("#4C8DFF"), None, 480, 2, dec!(1)),
            cells: vec![480, 0],
        }],
        totals: vec![480, 0],
        total: 480,
    };
    let v = WeeklyMapper::view(&matrix);
    assert_eq!(v.columns, ["Nov 2–8", "Nov 9–15"]);
    assert_eq!(
        v.rows[0].cells,
        [
            WeeklyCellView {
                text: "8:00".into(),
                empty: false
            },
            WeeklyCellView {
                text: "0:00".into(),
                empty: true
            }
        ]
    );
    assert_eq!(
        (v.rows[0].total.as_str(), v.totals.clone(), v.total.as_str()),
        ("8:00", vec!["8:00".to_string(), "0:00".to_string()], "8:00")
    );
}
