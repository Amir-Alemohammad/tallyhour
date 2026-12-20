mod support;

use rust_decimal_macros::dec;
use support::{d, utc, Fixture, TableText};
use tallyhour_core::types::report::{BillableFilter, GroupBy};
use tallyhour_core::types::{Currency, PayMode, Rounding, Settings};
use tallyhour_export::cell_text::CellText;
use tallyhour_export::document::{DocumentBuilder, SummaryTable};
use tallyhour_export::types::{
    AppliedFilters, Cell, ExportOptions, ReportKind, Row, RowStyle, SectionKind,
};

#[test]
fn statement_shows_the_working_for_the_spec_example() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    assert_eq!(
        (
            doc.title.as_str(),
            doc.period_label.as_str(),
            doc.employee.as_str(),
            doc.manager.as_str()
        ),
        (
            "Salary statement",
            "Nov 1 – Nov 30, 2026",
            "Alex Doe",
            "Sam Lee"
        )
    );
    assert_eq!(
        TableText::display(&doc.section(SectionKind::Hours).unwrap().table),
        [
            ["Required hours", "145:00"],
            ["Worked hours", "150:45"],
            ["Extra hours", "+5:45"],
        ]
    );
    assert_eq!(
        TableText::display(&doc.section(SectionKind::Pay).unwrap().table),
        [
            ["Effective hourly rate", "$17.93"],
            ["Salary for hours worked (up to required)", "$2,600.00"],
            ["Overtime pay (5h 45m × 1×)", "$103.10"],
            ["Salary due", "$2,703.10"]
        ]
    );
    assert_eq!(
        doc.footer,
        "Made with Tallyhour · rate $17.93/h · exact times"
    );
    assert!(doc.signature);
}

#[test]
fn settings_used_and_filters_are_printed() {
    let f = Fixture::spec();
    let mut input = f.input(ReportKind::Salary, Fixture::defaults());
    input.filters = AppliedFilters {
        project: Some("Platform API".into()),
        tag: None,
        billable: BillableFilter::Yes,
    };
    let doc = DocumentBuilder::build(&input);
    assert_eq!(
        doc.filters.as_deref(),
        Some("Project: Platform API · Billable only")
    );
    let section = doc.section(SectionKind::Settings).unwrap();
    assert_eq!(section.print_title.as_deref(), Some("Pay settings used"));
    assert!(!section.print_header);
    assert_eq!(
        TableText::display(&section.table),
        [
            ["Pay", "Monthly salary, $2,600.00"],
            ["Required hours basis", "145h · default"],
            ["Overtime multiplier", "1×"],
            ["Deduct missing hours", "Yes"],
            ["Rounding", "Off"]
        ]
    );
    let info = TableText::display_rows(&doc.info);
    assert_eq!(
        info[4],
        ["Filters", "Project: Platform API · Billable only"]
    );
}

#[test]
fn info_rows_omit_filters_when_none_are_active() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    assert_eq!(
        TableText::display_rows(&doc.info),
        [
            ["Employee", "Alex Doe"],
            ["Manager", "Sam Lee"],
            ["Period", "Nov 1 – Nov 30, 2026"],
            ["Time zone", "Asia/Tehran (UTC+03:30)"],
            ["Currency", "USD"]
        ]
    );
}

#[test]
fn info_rows_include_time_zone_after_period() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let info = TableText::display_rows(&doc.info);
    let row = |label: &str| info.iter().position(|cells| cells[0] == label).unwrap();
    assert_eq!(row("Time zone"), row("Period") + 1);
}

#[test]
fn missing_hours_hourly_pay_irt_and_rounding() {
    let settings = Settings {
        pay_mode: PayMode::Hourly,
        amount: dec!(20000),
        currency: Currency::Irt,
        rounding: Rounding::Min15,
        ..Fixture::spec_settings()
    };
    let f = Fixture::with(
        settings,
        vec![Fixture::entry(
            1,
            None,
            &[],
            "short",
            utc(2026, 11, 2, 8, 0),
            6000,
        )],
    );
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let hours = TableText::display(&doc.section(SectionKind::Hours).unwrap().table);
    assert_eq!(hours[2], ["Missing hours", "−45:00"]);
    let pay = TableText::display(&doc.section(SectionKind::Pay).unwrap().table);
    assert_eq!(pay[3], ["Salary due", "2,000,000 IRT"]);
    let settings = TableText::display(&doc.section(SectionKind::Settings).unwrap().table);
    assert_eq!(settings.len(), 4);
    assert_eq!(settings[0], ["Pay", "Hourly rate, 20,000 IRT"]);
    assert_eq!(settings[3], ["Rounding", "15 min"]);
    assert!(doc.footer.ends_with("rounded to 15 min"));
}

#[test]
fn an_empty_period_still_builds_a_statement() {
    let doc =
        DocumentBuilder::build(&Fixture::empty().input(ReportKind::Salary, Fixture::defaults()));
    let rows = TableText::display(&doc.section(SectionKind::Hours).unwrap().table);
    assert_eq!(
        (rows[1][1].as_str(), rows[2][0].as_str()),
        ("0:00", "Missing hours")
    );
}

#[test]
fn regular_pay_keeps_its_decimals_in_plain_text() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let regular = &doc.section(SectionKind::Pay).unwrap().table.rows[1].cells[1];
    assert_eq!(CellText::plain(regular), "2600.00");
}

#[test]
fn summary_table_lists_info_then_statement_then_settings() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let table = SummaryTable::of(&doc);
    let headers: Vec<&str> = table.columns.iter().map(|c| c.header.as_str()).collect();
    assert_eq!(headers, ["Item", "Value"]);
    let text = TableText::display(&table);
    assert_eq!(text.len(), 5 + 7 + 5);
    assert_eq!(
        (
            text[0][0].as_str(),
            text[5][0].as_str(),
            text[12][0].as_str()
        ),
        ("Employee", "Required hours", "Pay")
    );
}

#[test]
fn statement_is_left_out_when_the_kind_does_not_include_it() {
    let f = Fixture::spec();
    let options = tallyhour_export::types::ExportOptions {
        salary: false,
        ..Fixture::defaults()
    };
    let doc = DocumentBuilder::build(&f.input(ReportKind::Summary, options));
    assert!(doc.section(SectionKind::Hours).is_none());
    assert!(doc.section(SectionKind::Pay).is_none());
    assert!(doc.section(SectionKind::Settings).is_none());
}

#[test]
fn cell_text_display_and_plain() {
    let money = Cell::Money(dec!(2703.1), Currency::Usd);
    assert_eq!(
        (CellText::display(&money), CellText::plain(&money)),
        ("$2,703.10".to_string(), "2703.10".to_string())
    );
    let irt = Cell::Money(dec!(2703.4), Currency::Irt);
    assert_eq!(CellText::plain(&irt), "2703");
    let date = Cell::Date(d(2026, 11, 2));
    assert_eq!(
        (CellText::display(&date), CellText::plain(&date)),
        ("Nov 2".to_string(), "2026-11-02".to_string())
    );
    let empty = Cell::Text(String::new());
    assert_eq!(
        (CellText::display(&empty), CellText::plain(&empty)),
        ("—".to_string(), String::new())
    );
    assert_eq!(
        CellText::display(&Cell::Share(dec!(4115) / dec!(9045))),
        "45.5%"
    );
    assert_eq!(CellText::display(&Cell::SignedMinutes(-45)), "−0:45");
    assert_eq!(CellText::display(&Cell::SignedMinutes(345)), "+5:45");
    assert_eq!(CellText::display(&Cell::DecimalHours(9045)), "150.75");
    let plain = [Cell::Minutes(8700), Cell::SignedMinutes(-45)].map(|c| CellText::plain(&c));
    assert_eq!(plain, ["145:00", "−0:45"]);
    let printed = |cell: Cell| CellText::printed_cell(&cell);
    assert_eq!(printed(Cell::Minutes(8700)), "145h 00m");
    assert_eq!(printed(Cell::SignedMinutes(-45)), "−0h 45m");
    assert_eq!(printed(Cell::SignedMinutes(345)), "+5h 45m");
    assert_eq!(printed(Cell::DecimalHours(9045)), "150.75");
    assert_eq!(CellText::display(&Cell::Bool(true)), "Yes");
    assert_eq!(CellText::display(&Cell::Count(3)), "3");
    let time = Cell::Time(chrono::NaiveTime::from_hms_opt(8, 0, 0).unwrap());
    assert_eq!(CellText::display(&time), "08:00");
}

#[test]
fn printed_keeps_only_columns_with_a_print_width() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let mut section = doc.section(SectionKind::Hours).unwrap().clone();
    section.table.columns[0].print_width = None;
    let printed = section.printed();
    assert_eq!(printed.columns.len(), 1);
    assert_eq!(TableText::display(&printed)[0], ["145:00"]);
    assert_eq!(printed.rows.len(), 3);
}

#[test]
fn group_table_hours_shares_and_total() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Summary, Fixture::defaults()));
    let groups = doc.section(SectionKind::Groups).unwrap();
    assert_eq!(groups.sheet, "Projects");
    assert_eq!(
        TableText::display(&groups.table),
        [
            ["No project", "1", "82:10", "82.17", "54.5%"],
            ["Platform API", "1", "68:35", "68.58", "45.5%"],
            ["Total", "2", "150:45", "150.75", "100.0%"]
        ]
    );
    assert_eq!(
        TableText::headers(&groups.printed()),
        ["Project", "Hours", "Share"]
    );
}

#[test]
fn entries_are_oldest_first_with_every_column() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Detailed, Fixture::defaults()));
    let entries = doc.section(SectionKind::Entries).unwrap();
    let rows = TableText::plain(&entries.table);
    assert_eq!(
        rows[0],
        [
            "2026-11-02",
            "08:00",
            "04:35 (+3d)",
            "68:35",
            "68.58",
            "Platform API",
            "Rate limiter, \"v2\"",
            "backend",
            "Yes"
        ]
    );
    assert_eq!(rows[1][..3], ["2026-11-09", "08:00", "18:10 (+3d)"]);
    assert_eq!(
        TableText::headers(&entries.printed()),
        ["Date", "Description", "Project", "Duration"]
    );
    assert_eq!(TableText::display(&entries.printed())[1][1], "—");
}

#[test]
fn weekly_matrix_and_its_printed_week_list() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::defaults()));
    let weekly = doc.section(SectionKind::Weekly).unwrap();
    assert_eq!(
        TableText::headers(&weekly.table),
        [
            "Project",
            "Nov 1",
            "Nov 2–8",
            "Nov 9–15",
            "Nov 16–22",
            "Nov 23–29",
            "Nov 30",
            "Total"
        ]
    );
    assert_eq!(
        TableText::display(&weekly.printed())[2],
        ["Nov 9–15", "82:10"]
    );
    assert_eq!(
        TableText::display(&weekly.printed()).last().unwrap(),
        &["Total", "150:45"]
    );
}

#[test]
fn sections_follow_the_plan_and_spec_order() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::all_options()));
    let kinds: Vec<SectionKind> = doc.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds,
        [
            SectionKind::Hours,
            SectionKind::Pay,
            SectionKind::Settings,
            SectionKind::Groups,
            SectionKind::Weekly,
            SectionKind::Entries
        ]
    );
    let empty =
        DocumentBuilder::build(&Fixture::empty().input(ReportKind::Detailed, Fixture::defaults()));
    assert_eq!(
        TableText::plain(&empty.section(SectionKind::Entries).unwrap().table),
        [["Total", "", "", "0:00", "0.00", "", "", "", ""]]
    );
}

#[test]
fn end_cell_is_marked_only_when_the_entry_ends_on_a_later_day() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![
            Fixture::entry(1, None, &[], "overnight", utc(2026, 11, 2, 22, 0), 240),
            Fixture::entry(2, None, &[], "same day", utc(2026, 11, 3, 8, 0), 60),
            Fixture::entry(3, None, &[], "to midnight", utc(2026, 11, 4, 22, 0), 120),
        ],
    );
    let doc = DocumentBuilder::build(&f.input(ReportKind::Detailed, Fixture::defaults()));
    let rows = TableText::plain(&doc.section(SectionKind::Entries).unwrap().table);
    assert_eq!(rows[0][2], "02:00 (+1d)");
    assert_eq!(rows[1][2], "09:00");
    assert_eq!(rows[2][2], "00:00 (+1d)");
}

#[test]
fn tag_group_rows_may_over_count_but_the_total_is_the_report() {
    let f = Fixture::grouped(
        Fixture::spec_settings(),
        vec![
            Fixture::entry(1, None, &[1, 2], "both", utc(2026, 11, 2, 8, 0), 60),
            Fixture::entry(2, None, &[1], "one", utc(2026, 11, 3, 8, 0), 60),
        ],
        GroupBy::Tag,
    );
    let doc = DocumentBuilder::build(&f.input(ReportKind::Summary, Fixture::defaults()));
    let table = TableText::plain(&doc.section(SectionKind::Groups).unwrap().table);
    let (total, groups) = table.split_last().unwrap();
    assert_eq!(total[..4], ["Total", "2", "2:00", "2.00"]);
    let counted: u32 = groups
        .iter()
        .map(|row| row[1].parse::<u32>().unwrap())
        .sum();
    assert_eq!(counted, 3);
    assert_eq!(groups[0][..2], ["backend", "2"]);
    assert_eq!(groups[1][..2], ["ops", "1"]);
}

#[test]
fn end_marker_follows_the_real_end_date_when_rounding_is_on() {
    let settings = Settings {
        rounding: Rounding::Min15,
        ..Fixture::spec_settings()
    };
    let f = Fixture::with(
        settings,
        vec![Fixture::entry(
            1,
            None,
            &[],
            "late",
            utc(2026, 11, 2, 23, 40),
            22,
        )],
    );
    let doc = DocumentBuilder::build(&f.input(ReportKind::Detailed, Fixture::defaults()));
    let rows = TableText::plain(&doc.section(SectionKind::Entries).unwrap().table);
    assert_eq!(rows[0][2], "00:02 (+1d)");
}

#[test]
fn sheets_start_with_the_summary_and_follow_the_section_order() {
    let f = Fixture::spec();
    let names = |kind, options| -> Vec<String> {
        DocumentBuilder::build(&f.input(kind, options))
            .sheets()
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    };
    assert_eq!(
        names(ReportKind::Salary, Fixture::all_options()),
        ["Summary", "Projects", "Entries"]
    );
    let without_salary = ExportOptions {
        salary: false,
        ..Fixture::defaults()
    };
    assert_eq!(
        names(ReportKind::Weekly, without_salary),
        ["Summary", "Projects", "Weekly"]
    );
}

#[test]
fn printed_cells_blank_only_the_filler_of_total_rows() {
    let blank = Cell::Text(String::new());
    let total = Row::total(vec![
        Cell::Text("Total".into()),
        blank.clone(),
        Cell::Minutes(90),
    ]);
    let printed: Vec<String> = total
        .cells
        .iter()
        .map(|cell| CellText::printed(&total, cell))
        .collect();
    assert_eq!(printed, ["Total", "", "1h 30m"]);
    let normal = Row::normal(vec![blank.clone(), Cell::Minutes(90)]);
    assert_eq!(CellText::printed(&normal, &blank), "—");
    assert_eq!(CellText::printed(&normal, &normal.cells[1]), "1h 30m");
    assert_eq!(CellText::listed(&normal, &normal.cells[1]), "1:30");
    assert_eq!(CellText::listed(&total, &blank), "");
}

#[test]
fn statement_splits_into_hours_then_pay() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let kinds: Vec<SectionKind> = doc.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds[..3],
        [SectionKind::Hours, SectionKind::Pay, SectionKind::Settings]
    );
    let hours = doc.section(SectionKind::Hours).unwrap();
    let pay = doc.section(SectionKind::Pay).unwrap();
    assert_eq!(
        (hours.print_title.as_deref(), pay.print_title.as_deref()),
        (Some("Hours"), Some("Pay"))
    );
    assert_eq!(
        TableText::labels(hours),
        ["Required hours", "Worked hours", "Extra hours"]
    );
    assert_eq!(
        TableText::labels(pay),
        [
            "Effective hourly rate",
            "Salary for hours worked (up to required)",
            "Overtime pay (5h 45m × 1×)",
            "Salary due"
        ]
    );
    let styles: Vec<RowStyle> = pay.table.rows.iter().map(|row| row.style).collect();
    assert_eq!(
        styles,
        [
            RowStyle::Normal,
            RowStyle::Normal,
            RowStyle::Normal,
            RowStyle::Due
        ]
    );
}

#[test]
fn hourly_pay_splits_the_same_way() {
    let f = Fixture::with(
        Settings {
            pay_mode: PayMode::Hourly,
            ..Fixture::spec_settings()
        },
        vec![],
    );
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let kinds: Vec<SectionKind> = doc.sections.iter().map(|s| s.kind).collect();
    assert_eq!(
        kinds[..3],
        [SectionKind::Hours, SectionKind::Pay, SectionKind::Settings]
    );
    let pay = doc.section(SectionKind::Pay).unwrap();
    assert_eq!(pay.table.rows.last().unwrap().style, RowStyle::Due);
}

#[test]
fn captioned_summary_adds_a_bold_caption_before_each_group() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let table = SummaryTable::with_captions(&doc);
    let text = TableText::display(&table);
    assert_eq!(text.len(), 5 + (1 + 3) + (1 + 4) + (1 + 5));
    for (at, caption) in [(5, "Hours"), (9, "Pay"), (14, "Pay settings used")] {
        assert_eq!(text[at][0], caption);
        assert_eq!(table.rows[at].cells[1], Cell::Text(String::new()));
        assert_eq!(table.rows[at].style, RowStyle::Strong);
    }
    assert_eq!(text[6][0], "Required hours");
}

#[test]
fn weekly_section_carries_a_chart() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::defaults()));
    let weekly = doc.section(SectionKind::Weekly).unwrap();
    let chart = weekly.print_chart.as_ref().unwrap();
    let list = TableText::display(&weekly.printed());
    let labels: Vec<&str> = chart.bars.iter().map(|bar| bar.label.as_str()).collect();
    let expected: Vec<&str> = list[..list.len() - 1]
        .iter()
        .map(|row| row[0].as_str())
        .collect();
    assert_eq!(labels, expected);
    let minutes: Vec<i64> = chart.bars.iter().map(|bar| bar.minutes).collect();
    assert_eq!(minutes, [0, 4115, 4930, 0, 0, 0]);
    assert_eq!(chart.total_minutes, 9045);
    assert_eq!(weekly.print_title.as_deref(), Some("Hours by week"));
    assert_eq!(chart.tallest(), 4930);
}

#[test]
fn long_periods_have_no_chart() {
    let f = Fixture::weekly(&[60; 14]);
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::defaults()));
    assert!(doc
        .section(SectionKind::Weekly)
        .unwrap()
        .print_title
        .is_none());
    assert!(doc
        .section(SectionKind::Weekly)
        .unwrap()
        .print_chart
        .is_none());
    let f = Fixture::weekly(&[60; 13]);
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::defaults()));
    assert!(doc
        .section(SectionKind::Weekly)
        .unwrap()
        .print_chart
        .is_some());
}
