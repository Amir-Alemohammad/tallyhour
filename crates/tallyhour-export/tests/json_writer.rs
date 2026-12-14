mod support;

use rust_decimal_macros::dec;
use support::{utc, Fixture, TableText};
use tallyhour_core::types::report::{BillableFilter, GroupBy};
use tallyhour_core::types::{Currency, Settings};
use tallyhour_export::cell_text::CellText;
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::types::{AppliedFilters, ExportOptions, ReportKind, RowStyle, SectionKind};
use tallyhour_export::writers::JsonWriter;

#[test]
fn schema_one_with_period_settings_totals_and_pay() {
    let v = Fixture::json(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    assert_eq!(
        (
            v["schema"].as_u64(),
            v["generator"].as_str(),
            v["report"].as_str(),
            v["title"].as_str(),
            v["period"]["start"].as_str(),
            v["period"]["end"].as_str(),
            v["employee"].as_str(),
            v["manager"].as_str(),
        ),
        (
            Some(1),
            Some("Tallyhour"),
            Some("salary-statement"),
            Some("Salary statement"),
            Some("2026-11-01"),
            Some("2026-11-30"),
            Some("Alex Doe"),
            Some("Sam Lee"),
        )
    );
    assert_eq!(
        (
            v["settings"]["pay_mode"].as_str(),
            v["settings"]["currency"].as_str(),
            v["settings"]["amount"].as_str(),
            v["settings"]["required_hours_default"].as_u64(),
            v["settings"]["required_note"].as_str(),
            v["settings"]["overtime"].as_str(),
            v["settings"]["deduct_missing"].as_bool(),
            v["settings"]["rounding"].as_str(),
        ),
        (
            Some("monthly"),
            Some("USD"),
            Some("2600"),
            Some(145),
            Some("145h · default"),
            Some("1"),
            Some(true),
            Some("off"),
        )
    );
    assert_eq!(
        (
            v["totals"]["entries"].as_u64(),
            v["totals"]["worked_minutes"].as_i64(),
            v["totals"]["worked"].as_str(),
            v["totals"]["worked_decimal_hours"].as_str(),
            v["totals"]["required_minutes"].as_i64(),
            v["totals"]["required"].as_str(),
            v["totals"]["difference_minutes"].as_i64(),
            v["totals"]["difference"].as_str(),
        ),
        (
            Some(2),
            Some(9045),
            Some("150:45"),
            Some("150.75"),
            Some(8700),
            Some("145:00"),
            Some(345),
            Some("+5:45"),
        )
    );
    assert_eq!(
        (
            v["pay"]["hourly_rate"].as_str(),
            v["pay"]["regular_label"].as_str(),
            v["pay"]["regular_pay"].as_str(),
            v["pay"]["overtime_minutes"].as_i64(),
            v["pay"]["overtime_factor"].as_str(),
            v["pay"]["overtime_pay"].as_str(),
            v["pay"]["total"].as_str(),
        ),
        (
            Some("17.93"),
            Some("Salary for hours worked (up to required)"),
            Some("2600.00"),
            Some(345),
            Some("1"),
            Some("103.10"),
            Some("2703.10"),
        )
    );
    assert_eq!(v["groups"]["by"].as_str(), Some("project"));
    let row = &v["groups"]["rows"][1];
    assert_eq!(
        (
            row["name"].as_str(),
            row["entries"].as_u64(),
            row["minutes"].as_i64(),
            row["hours"].as_str(),
            row["decimal_hours"].as_str(),
            row["share"].as_str(),
        ),
        (
            Some("Platform API"),
            Some(1),
            Some(4115),
            Some("68:35"),
            Some("68.58"),
            Some("45.5"),
        )
    );
    assert!(v["entries"].is_null() && v["weekly"].is_null());
}

#[test]
fn sections_and_filters_follow_the_options() {
    let f = Fixture::spec();
    let mut input = f.input(
        ReportKind::Detailed,
        ExportOptions {
            salary: false,
            groups: false,
            entries: false,
            signature: false,
        },
    );
    input.filters = AppliedFilters {
        project: None,
        tag: Some("backend".into()),
        billable: BillableFilter::Any,
    };
    let v: serde_json::Value = serde_json::from_slice(&JsonWriter::write(&input).unwrap()).unwrap();
    assert!(v["pay"].is_null() && v["groups"].is_null());
    assert_eq!(v["entries"][0]["tags"], serde_json::json!(["backend"]));
    assert_eq!(v["filters"]["text"].as_str(), Some("Tag: backend"));
    assert_eq!(
        (
            v["filters"]["project"].is_null(),
            v["filters"]["tag"].as_str(),
            v["filters"]["billable"].as_str()
        ),
        (true, Some("backend"), Some("any"))
    );
}

#[test]
fn pretty_printed_and_empty_period() {
    let bytes =
        JsonWriter::write(&Fixture::empty().input(ReportKind::Detailed, Fixture::defaults()))
            .unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("{\n  \"schema\": 1,"));
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["entries"], serde_json::json!([]));
    assert!(v["filters"]["text"].is_null());
    assert_eq!(v["totals"]["worked_minutes"].as_i64(), Some(0));
}

#[test]
fn keys_follow_the_section_order() {
    let bytes =
        JsonWriter::write(&Fixture::spec().input(ReportKind::Weekly, Fixture::all_options()))
            .unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let keys = [
        "schema",
        "generator",
        "report",
        "title",
        "period",
        "employee",
        "manager",
        "filters",
        "totals",
        "pay",
        "settings",
        "groups",
        "weekly",
        "entries",
    ];
    let positions: Vec<usize> = keys
        .iter()
        .map(|key| text.find(&format!("\n  \"{key}\":")).expect(key))
        .collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] < pair[1]),
        "{positions:?}"
    );
    assert!(text.starts_with("{\n  \"schema\""));
}

#[test]
fn weekly_matrix_is_exported() {
    let v = Fixture::json(&Fixture::spec(), ReportKind::Weekly, Fixture::defaults());
    let weekly = &v["weekly"];
    assert_eq!(weekly["columns"][1]["label"].as_str(), Some("Nov 2–8"));
    assert_eq!(weekly["columns"][1]["start"].as_str(), Some("2026-11-02"));
    assert_eq!(weekly["columns"][1]["end"].as_str(), Some("2026-11-08"));
    assert_eq!(weekly["rows"][1]["name"].as_str(), Some("Platform API"));
    assert_eq!(weekly["rows"][1]["minutes"][1].as_i64(), Some(4115));
    assert_eq!(weekly["rows"][1]["total"].as_i64(), Some(4115));
    assert_eq!(weekly["totals"][2].as_i64(), Some(4930));
    assert_eq!(weekly["total"].as_i64(), Some(9045));
}

#[test]
fn entries_are_oldest_first_in_the_table_order_and_carry_the_end_date() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![
            Fixture::entry(1, Some(1), &[1, 2], "Late", utc(2026, 11, 9, 8, 0), 60),
            Fixture::entry(2, None, &[], "Overnight", utc(2026, 11, 3, 22, 0), 240),
            Fixture::entry(3, None, &[], "Early", utc(2026, 11, 3, 8, 0), 90),
        ],
    );
    let v = Fixture::json(&f, ReportKind::Detailed, Fixture::all_options());
    let json_order: Vec<&str> = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["description"].as_str().unwrap())
        .collect();
    assert_eq!(json_order, ["Early", "Overnight", "Late"]);
    let document = DocumentBuilder::build(&f.input(ReportKind::Detailed, Fixture::all_options()));
    let table = &document.section(SectionKind::Entries).unwrap().table;
    let description = TableText::headers(table)
        .iter()
        .position(|header| header == "Description")
        .unwrap();
    let table_order: Vec<String> = table
        .rows
        .iter()
        .filter(|row| row.style == RowStyle::Normal)
        .map(|row| CellText::plain(&row.cells[description]))
        .collect();
    assert_eq!(table_order, json_order);

    let overnight = &v["entries"][1];
    assert_eq!(
        (
            overnight["date"].as_str(),
            overnight["start"].as_str(),
            overnight["end"].as_str(),
            overnight["end_date"].as_str(),
            overnight["minutes"].as_i64(),
            overnight["duration"].as_str(),
            overnight["decimal_hours"].as_str(),
            overnight["project"].as_str(),
            overnight["billable"].as_bool(),
        ),
        (
            Some("2026-11-03"),
            Some("22:00"),
            Some("02:00"),
            Some("2026-11-04"),
            Some(240),
            Some("4:00"),
            Some("4.00"),
            Some("No project"),
            Some(true),
        )
    );
    let same_day = &v["entries"][0];
    assert_eq!(same_day["end_date"].as_str(), Some("2026-11-03"));
    assert_eq!(
        v["entries"][2]["tags"],
        serde_json::json!(["backend", "ops"])
    );
}

#[test]
fn missing_hours_and_whole_currency_money() {
    let settings = Settings {
        currency: Currency::Irt,
        amount: dec!(187137931),
        ..Fixture::spec_settings()
    };
    let f = Fixture::grouped(
        settings,
        vec![Fixture::entry(
            1,
            None,
            &[],
            "x",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
        GroupBy::Day,
    );
    let v = Fixture::json(&f, ReportKind::Salary, Fixture::defaults());
    assert_eq!(v["totals"]["difference_minutes"].as_i64(), Some(-8640));
    assert_eq!(v["totals"]["difference"].as_str(), Some("−144:00"));
    assert_eq!(
        v["pay"]["regular_pay"].as_str().map(|s| s.contains('.')),
        Some(false)
    );
    assert_eq!(v["groups"]["by"].as_str(), Some("day"));
}

#[test]
fn json_export_has_time_zone() {
    let named = Settings {
        time_zone: Some("Asia/Tehran".to_string()),
        ..Fixture::spec_settings()
    };
    let fixture = Fixture::with(named, Vec::new());
    let v = Fixture::json(&fixture, ReportKind::Salary, Fixture::defaults());
    assert_eq!(v["settings"]["time_zone"].as_str(), Some("Asia/Tehran"));
    let system = Fixture::json(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    assert!(system["settings"]["time_zone"].is_null());
}
