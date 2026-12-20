mod support;

use support::{utc, Fixture};
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::types::ReportKind;
use tallyhour_export::writers::CsvWriter;

#[test]
fn summary_csv_header_matches_the_mockup() {
    let f = Fixture::spec();
    let text = Fixture::csv(&f, ReportKind::Summary);
    assert_eq!(
        text,
        "Project,Entries,Hours,Decimal hours,Share\nNo project,1,82:10,82.17,54.5%\nPlatform API,1,68:35,68.58,45.5%\n"
    );
}

#[test]
fn salary_csv_is_the_item_value_statement() {
    let lines: Vec<String> = Fixture::csv(&Fixture::spec(), ReportKind::Salary)
        .lines()
        .map(String::from)
        .collect();
    assert_eq!(lines[0], "Item,Value");
    assert_eq!(
        lines[1..7],
        [
            "Employee,Alex Doe",
            "Manager,Sam Lee",
            "Period,\"Nov 1 – Nov 30, 2026\"",
            "Time zone,Asia/Tehran (UTC+03:30)",
            "Currency,USD",
            "Required hours,145:00"
        ]
    );
    assert!(lines.contains(&"Extra hours,+5:45".to_string()));
    assert!(lines.contains(&"Salary due,2703.10".to_string()));
    assert!(lines.contains(&"Pay,\"Monthly salary, $2,600.00\"".to_string()));
}

#[test]
fn detailed_csv_quotes_and_guards_text() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![
            Fixture::entry(
                1,
                Some(1),
                &[1],
                "Rate limiter, \"v2\"\nline two",
                utc(2026, 11, 2, 8, 0),
                60,
            ),
            Fixture::entry(2, None, &[], "=SUM(A1:A9)", utc(2026, 11, 3, 8, 0), 60),
            Fixture::entry(3, None, &[], "-fix", utc(2026, 11, 4, 8, 0), 60),
        ],
    );
    let text = Fixture::csv(&f, ReportKind::Detailed);
    assert!(text
        .starts_with("Date,Start (Asia/Tehran),End (Asia/Tehran),Duration,Decimal hours,Project,Description,Tags,Billable\n"));
    assert!(text.contains("\"Rate limiter, \"\"v2\"\"\nline two\""));
    assert!(text.contains(",'=SUM(A1:A9),"));
    assert!(text.contains(",'-fix,"));
    assert!(!text.contains("Total"));
}

#[test]
fn guard_covers_plus_and_at_but_not_other_cells() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![
            Fixture::entry(1, None, &[], "+1 call", utc(2026, 11, 2, 8, 0), 60),
            Fixture::entry(2, None, &[], "@sam ping", utc(2026, 11, 3, 8, 0), 60),
            Fixture::entry(3, None, &[], "plain =x", utc(2026, 11, 4, 8, 0), 60),
            Fixture::entry(4, None, &[], "\tTab", utc(2026, 11, 5, 8, 0), 60),
            Fixture::entry(5, None, &[], "\rCR", utc(2026, 11, 6, 8, 0), 60),
        ],
    );
    let text = Fixture::csv(&f, ReportKind::Detailed);
    assert!(text.contains(",'+1 call,"));
    assert!(text.contains(",'@sam ping,"));
    assert!(text.contains(",plain =x,"));
    assert!(text.contains(",'\tTab,"));
    assert!(text.contains(",\"'\rCR\","));
    assert!(text.contains("2026-11-02,08:00,09:00,1:00,1.00,"));
}

#[test]
fn weekly_csv_and_an_empty_period() {
    assert!(Fixture::csv(&Fixture::spec(), ReportKind::Weekly)
        .starts_with("Project,Nov 1,Nov 2–8,Nov 9–15,Nov 16–22,Nov 23–29,Nov 30,Total\n"));
    assert_eq!(
        Fixture::csv(&Fixture::empty(), ReportKind::Detailed),
        "Date,Start (Asia/Tehran),End (Asia/Tehran),Duration,Decimal hours,Project,Description,Tags,Billable\n"
    );
}

#[test]
fn csv_starts_with_a_utf8_bom() {
    let doc =
        DocumentBuilder::build(&Fixture::spec().input(ReportKind::Summary, Fixture::defaults()));
    assert_eq!(CsvWriter::write(&doc).unwrap()[..3], [0xEF, 0xBB, 0xBF]);
}

#[test]
fn detailed_csv_time_headers_name_the_zone() {
    let text = Fixture::csv(&Fixture::spec(), ReportKind::Detailed);
    let header = text.lines().next().unwrap();
    assert!(header.starts_with("Date,Start (Asia/Tehran),End (Asia/Tehran),Duration,"));
}

#[test]
fn summary_and_weekly_csv_headers_stay_zone_free() {
    for kind in [ReportKind::Summary, ReportKind::Weekly] {
        let text = Fixture::csv(&Fixture::spec(), kind);
        assert!(!text.lines().next().unwrap().contains("Asia/Tehran"));
    }
}

#[test]
fn salary_csv_rows_are_unchanged() {
    let text = Fixture::csv(&Fixture::spec(), ReportKind::Salary);
    let items: Vec<&str> = text
        .lines()
        .skip(1)
        .map(|line| line.split(',').next().unwrap())
        .collect();
    assert_eq!(
        items,
        [
            "Employee",
            "Manager",
            "Period",
            "Time zone",
            "Currency",
            "Required hours",
            "Worked hours",
            "Extra hours",
            "Effective hourly rate",
            "Salary for hours worked (up to required)",
            "Overtime pay (5h 45m × 1×)",
            "Salary due",
            "Pay",
            "Required hours basis",
            "Overtime multiplier",
            "Deduct missing hours",
            "Rounding"
        ]
    );
}
