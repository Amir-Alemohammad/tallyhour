mod support;

use support::{utc, Fixture, XlsxReader};
use tallyhour_core::types::report::BillableFilter;
use tallyhour_core::types::{Currency, Settings};
use tallyhour_export::types::{AppliedFilters, ExportOptions, ReportKind};

#[test]
fn one_sheet_per_section() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    assert_eq!(
        XlsxReader::sheet_names(&bytes),
        ["Summary", "Projects", "Entries"]
    );
    let weekly = Fixture::xlsx(&Fixture::spec(), ReportKind::Weekly, Fixture::defaults());
    assert_eq!(
        XlsxReader::sheet_names(&weekly),
        ["Summary", "Projects", "Weekly"]
    );
}

#[test]
fn hours_and_money_stay_numeric() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    let hours = XlsxReader::cell(&bytes, 2, "C2");
    assert!(!hours.shared_string);
    assert!((hours.value.parse::<f64>().unwrap() - 4930.0 / 1440.0).abs() < 1e-9);
    let decimal = XlsxReader::cell(&bytes, 2, "D2").value.parse::<f64>();
    assert!((decimal.unwrap() - 4930.0 / 60.0).abs() < 1e-9);
    let styles = XlsxReader::styles(&bytes);
    assert!(
        styles.contains("[h]:mm")
            && styles.contains("0.0%")
            && styles.contains("&quot;$&quot;#,##0.00")
    );
    let salary_due = XlsxReader::find(&bytes, 1, "Salary due").unwrap();
    assert_eq!(
        XlsxReader::cell(&bytes, 1, &format!("B{salary_due}")).value,
        "2703.1"
    );
}

#[test]
fn formula_like_text_is_a_string() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "=1+1",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    let bytes = Fixture::xlsx(&f, ReportKind::Detailed, Fixture::defaults());
    let entries = XlsxReader::sheet_names(&bytes)
        .iter()
        .position(|n| n == "Entries")
        .unwrap()
        + 1;
    let cell = XlsxReader::cell(&bytes, entries, "G2");
    assert!(cell.shared_string);
    assert_eq!(cell.value, "=1+1");
}

#[test]
fn irt_money_format_and_an_empty_period() {
    let irt = Fixture::with(
        Settings {
            currency: Currency::Irt,
            ..Fixture::spec_settings()
        },
        vec![],
    );
    let styles = XlsxReader::styles(&Fixture::xlsx(
        &irt,
        ReportKind::Salary,
        Fixture::defaults(),
    ));
    assert!(styles.contains("#,##0 &quot;IRT&quot;"));
    let empty = Fixture::xlsx(&Fixture::empty(), ReportKind::Detailed, Fixture::defaults());
    assert_eq!(
        XlsxReader::sheet_names(&empty),
        ["Summary", "Projects", "Entries"]
    );
}

#[test]
fn missing_hours_keep_their_label_and_a_positive_value() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "Short month",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    let bytes = Fixture::xlsx(&f, ReportKind::Salary, Fixture::defaults());
    let row = XlsxReader::find(&bytes, 1, "Missing hours").unwrap();
    let value = XlsxReader::cell(&bytes, 1, &format!("B{row}"));
    assert!(!value.shared_string);
    assert!((value.value.parse::<f64>().unwrap() - 8640.0 / 1440.0).abs() < 1e-9);
}

#[test]
fn summary_names_the_filters_even_without_the_salary_block() {
    let f = Fixture::spec();
    let mut input = f.input(
        ReportKind::Detailed,
        ExportOptions {
            salary: false,
            groups: false,
            entries: true,
            signature: false,
        },
    );
    input.filters = AppliedFilters {
        project: Some("Platform API".into()),
        tag: None,
        billable: BillableFilter::Yes,
    };
    let document = tallyhour_export::document::DocumentBuilder::build(&input);
    let bytes = tallyhour_export::writers::XlsxWriter::write(&document).unwrap();
    assert_eq!(XlsxReader::sheet_names(&bytes), ["Summary", "Entries"]);
    let row = XlsxReader::find(&bytes, 1, "Filters").unwrap();
    assert_eq!(
        XlsxReader::cell(&bytes, 1, &format!("B{row}")).value,
        "Project: Platform API · Billable only"
    );
    assert!(XlsxReader::find(&bytes, 1, "Salary due").is_none());
}

#[test]
fn times_are_cells_and_a_day_marked_end_is_text() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "Night shift",
            utc(2026, 11, 3, 22, 0),
            240,
        )],
    );
    let bytes = Fixture::xlsx(&f, ReportKind::Detailed, Fixture::defaults());
    let date = XlsxReader::cell(&bytes, 3, "A2");
    assert!(!date.shared_string);
    assert_eq!(date.value.parse::<f64>().unwrap().floor(), 46329.0);
    let start = XlsxReader::cell(&bytes, 3, "B2");
    assert!(!start.shared_string);
    assert!((start.value.parse::<f64>().unwrap() - 22.0 / 24.0).abs() < 1e-9);
    let end = XlsxReader::cell(&bytes, 3, "C2");
    assert!(end.shared_string);
    assert_eq!(end.value, "02:00 (+1d)");
}

#[test]
fn worked_hours_are_bound_to_the_hours_format() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    let row = XlsxReader::find(&bytes, 1, "Worked hours").unwrap();
    let at = format!("B{row}");
    let worked = XlsxReader::cell(&bytes, 1, &at);
    assert!((worked.value.parse::<f64>().unwrap() - 9045.0 / 1440.0).abs() < 1e-9);
    assert_eq!(XlsxReader::number_format(&bytes, 1, &at), "[h]:mm");
}

#[test]
fn summary_sheet_has_bold_captions() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    for (caption, first) in [
        ("Hours", "Required hours"),
        ("Pay", "Effective hourly rate"),
        ("Pay settings used", "Pay"),
    ] {
        let row = XlsxReader::find(&bytes, 1, caption).unwrap();
        assert_eq!(XlsxReader::cell(&bytes, 1, &format!("B{row}")).value, "");
        let next = XlsxReader::cell(&bytes, 1, &format!("A{}", row + 1));
        assert_eq!(next.value, first);
    }
}

#[test]
fn no_captions_without_the_statement() {
    let options = ExportOptions {
        salary: false,
        ..Fixture::defaults()
    };
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Summary, options);
    for caption in ["Hours", "Pay", "Pay settings used"] {
        assert!(XlsxReader::find(&bytes, 1, caption).is_none());
    }
}
