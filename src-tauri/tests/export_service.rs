mod support;

use support::{
    export_request, filter_input, monthly, named, only_project, query, tempdir, utc, ReportStore,
};
use tallyhour_export::types::{CellTone, ExportFormat, ExportOptionKey, ExportOptions, ReportKind};
use tallyhour_lib::errors::AppError;
use tallyhour_lib::types::{BillableChoice, ExportRequest};

#[test]
fn the_pdf_preview_matches_the_reports_view() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 9045);
    let preview = store
        .exports()
        .preview(&export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        ))
        .unwrap();
    assert_eq!(
        (
            preview.file_name.as_str(),
            preview.locked,
            preview.text.is_none()
        ),
        (
            "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf",
            Some(ExportOptionKey::Salary),
            true
        )
    );
    let page = preview.page.unwrap();
    assert_eq!(
        (
            page.title.as_str(),
            page.manager_line.as_str(),
            page.signature.len()
        ),
        ("Salary statement", "To: Sam Lee", 2)
    );
    let (hours, pay) = (&page.tables[0], &page.tables[1]);
    let report = store
        .service()
        .report(&query("2026-11-01", "2026-11-30"))
        .unwrap();
    assert_eq!(
        pay.rows.last().unwrap().cells,
        [
            "Salary due".to_string(),
            format!("${}", report.kpis.salary.amount)
        ]
    );
    assert_eq!(hours.rows[1].cells[1], report.total_hours);
}

#[test]
fn preview_rows_carry_due_and_tones() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 9045);
    let page = store
        .exports()
        .preview(&export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        ))
        .unwrap()
        .page
        .unwrap();
    let (hours, pay) = (&page.tables[0], &page.tables[1]);
    let due = pay.rows.last().unwrap();
    assert_eq!((due.due, due.strong), (true, false));
    assert!(pay.rows[..pay.rows.len() - 1].iter().all(|row| !row.due));
    assert_eq!(hours.rows[2].tones, [CellTone::Plain, CellTone::Extra]);
    assert!(!hours.rows[2].due);
}

#[test]
fn the_preview_leaves_out_the_pay_settings() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 9045);
    let page = store
        .exports()
        .preview(&export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        ))
        .unwrap()
        .page
        .unwrap();
    let titles: Vec<Option<&str>> = page.tables.iter().map(|t| t.title.as_deref()).collect();
    assert!(!titles.contains(&Some("Pay settings used")), "{titles:?}");
}

#[test]
fn filters_and_group_by_come_from_the_request() {
    let store = ReportStore::new(&named(monthly()));
    let api = store.project("Platform API");
    store.entry("a", Some(api), &[], utc(2026, 11, 2, 8, 0), 120);
    store.entry("b", None, &[], utc(2026, 11, 3, 8, 0), 60);
    let request = ExportRequest {
        filter: only_project(api),
        format: ExportFormat::Csv,
        kind: ReportKind::Summary,
        ..export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Csv,
            ReportKind::Summary,
        )
    };
    let text = store.exports().preview(&request).unwrap().text.unwrap();
    assert_eq!(
        text,
        "Project,Entries,Hours,Decimal hours,Share\nPlatform API,1,2:00,2.00,100.0%\n"
    );
    let pdf = store
        .exports()
        .preview(&ExportRequest {
            format: ExportFormat::Pdf,
            ..request
        })
        .unwrap()
        .page
        .unwrap();
    assert_eq!(
        pdf.filters.as_deref(),
        Some("Filters: Project: Platform API")
    );
}

#[test]
fn preview_caps_entries_at_fourteen() {
    let store = ReportStore::new(&named(monthly()));
    for day in 2..=21 {
        store.entry("x", None, &[], utc(2026, 11, day, 8, 0), 60);
    }
    let request = ExportRequest {
        options: ExportOptions {
            salary: false,
            groups: false,
            entries: true,
            signature: false,
        },
        ..export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Detailed,
        )
    };
    let entries = store
        .exports()
        .preview(&request)
        .unwrap()
        .page
        .unwrap()
        .tables
        .pop()
        .unwrap();
    assert_eq!(
        (entries.rows.len(), entries.note.as_deref()),
        (15, Some("… and 6 more entries"))
    );
}

fn weekly_table(store: &ReportStore, end: &str) -> tallyhour_lib::types::PreviewTable {
    let request = export_request("2026-11-01", end, ExportFormat::Pdf, ReportKind::Weekly);
    let page = store.exports().preview(&request).unwrap().page.unwrap();
    page.tables
        .into_iter()
        .find(|table| {
            table
                .columns
                .first()
                .is_some_and(|column| column.header == "Week")
        })
        .unwrap()
}

#[test]
fn weekly_preview_is_a_chart() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("a", None, &[], utc(2026, 11, 2, 8, 0), 1630);
    store.entry("b", None, &[], utc(2026, 11, 10, 8, 0), 815);
    let chart = weekly_table(&store, "2026-11-30").chart.unwrap();
    let values: Vec<&str> = chart.bars.iter().map(|bar| bar.value.as_str()).collect();
    let percents: Vec<u8> = chart.bars.iter().map(|bar| bar.percent).collect();
    assert_eq!(values, ["0:00", "27:10", "13:35", "0:00", "0:00", "0:00"]);
    assert_eq!(percents, [0, 100, 50, 0, 0, 0]);
    assert_eq!(
        (chart.total_label.as_str(), chart.total.as_str()),
        ("Total", "40:45")
    );
}

#[test]
fn a_long_period_previews_the_week_table() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("a", None, &[], utc(2026, 11, 2, 8, 0), 60);
    let table = weekly_table(&store, "2027-03-31");
    assert!(table.chart.is_none());
    assert!(table.rows.len() > 14);
}

#[test]
fn write_to_saves_the_bytes_or_reports_io() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    let path = dir.path().join("out.json");
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Json,
        ReportKind::Salary,
    );
    let saved = store
        .exports()
        .load(&request)
        .unwrap()
        .write_to(&path)
        .unwrap();
    assert_eq!(saved.file_name, "out.json");
    assert!(std::fs::read_to_string(&path)
        .unwrap()
        .starts_with("{\n  \"schema\": 1,"));
    let missing = dir.path().join("gone").join("out.json");
    assert!(matches!(
        store.exports().load(&request).unwrap().write_to(&missing),
        Err(AppError::Io(_))
    ));
}

#[test]
fn a_loaded_job_writes_the_pdf_without_the_database() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 120);
    let job = store
        .exports()
        .load(&export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        ))
        .unwrap();
    drop(store);
    let dir = tempdir();
    let path = dir.path().join("statement.pdf");
    let saved = job.write_to(&path).unwrap();
    assert_eq!(saved.file_name, "statement.pdf");
    assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF"));
}

#[test]
fn bad_periods_and_unknown_filters_are_refused() {
    let store = ReportStore::new(&monthly());
    assert_eq!(
        store
            .exports()
            .preview(&export_request(
                "2026-11-30",
                "2026-11-01",
                ExportFormat::Pdf,
                ReportKind::Salary
            ))
            .unwrap_err(),
        AppError::InvalidInput("Pick a valid period".into())
    );
    let unknown = ExportRequest {
        filter: only_project(999),
        ..export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        )
    };
    assert_eq!(
        store.exports().preview(&unknown).unwrap_err(),
        AppError::NotFound
    );
}

#[test]
fn a_filtered_export_keeps_the_unfiltered_required_hours() {
    let store = ReportStore::new(&named(monthly()));
    let api = store.project("Platform API");
    store.entry("a", Some(api), &[], utc(2026, 11, 2, 8, 0), 120);
    store.entry("b", None, &[], utc(2026, 11, 3, 8, 0), 60);
    let request = ExportRequest {
        filter: only_project(api),
        ..export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        )
    };
    let page = store.exports().preview(&request).unwrap().page.unwrap();
    let required = &store
        .service()
        .report(&query("2026-11-01", "2026-11-30"))
        .unwrap()
        .kpis
        .required;
    let row = &page.tables[0].rows[0].cells;
    assert_eq!(row[0], "Required hours");
    assert_eq!(
        row[1],
        format!(
            "{}:{}",
            required.hours,
            required.minutes.as_deref().unwrap_or("00")
        )
    );
}

#[test]
fn an_unknown_tag_is_not_found() {
    let store = ReportStore::new(&monthly());
    let request = ExportRequest {
        filter: filter_input(None, Some(999), BillableChoice::Any),
        ..export_request(
            "2026-11-01",
            "2026-11-30",
            ExportFormat::Pdf,
            ReportKind::Salary,
        )
    };
    assert_eq!(
        store.exports().preview(&request).unwrap_err(),
        AppError::NotFound
    );
}

#[test]
fn a_cancelled_dialog_writes_nothing() {
    let store = ReportStore::new(&named(monthly()));
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Json,
        ReportKind::Salary,
    );
    assert_eq!(store.save_picked(&request, None), Ok(None));
}

#[test]
fn a_picked_path_is_written_and_reported() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    let path = dir.path().join("picked.json");
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Json,
        ReportKind::Salary,
    );
    let saved = store
        .save_picked(&request, Some(path.clone()))
        .unwrap()
        .unwrap();
    assert_eq!(saved.file_name, "picked.json");
    assert!(path.exists());
}

#[test]
fn a_picked_name_gets_the_formats_extension() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Pdf,
        ReportKind::Salary,
    );
    let names: Vec<String> = ["statement", "x.txt", "ok.pdf"]
        .iter()
        .map(|name| {
            let saved = store
                .save_picked(&request, Some(dir.path().join(name)))
                .unwrap()
                .unwrap();
            assert!(std::path::Path::new(&saved.path).exists());
            saved.file_name
        })
        .collect();
    assert_eq!(names, ["statement.pdf", "x.txt.pdf", "ok.pdf"]);
}

#[test]
fn extension_edge_cases_are_handled() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    std::fs::create_dir(dir.path().join("dir.v1")).unwrap();
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Pdf,
        ReportKind::Salary,
    );
    let names: Vec<String> = ["x.PDF", "dir.v1/statement", ".pdf", "x."]
        .iter()
        .map(|name| {
            let saved = store
                .save_picked(&request, Some(dir.path().join(name)))
                .unwrap()
                .unwrap();
            saved.file_name
        })
        .collect();
    assert_eq!(names, ["x.PDF", "statement.pdf", ".pdf.pdf", "x.pdf"]);
}

#[test]
fn an_extended_path_that_already_exists_is_not_overwritten() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    let existing = dir.path().join("statement.pdf");
    std::fs::write(&existing, b"keep me").unwrap();
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Pdf,
        ReportKind::Salary,
    );
    let result = store.save_picked(&request, Some(dir.path().join("statement")));
    match result {
        Err(AppError::InvalidInput(message)) => {
            assert_eq!(message, "statement.pdf already exists")
        }
        other => panic!("expected InvalidInput, got {other:?}"),
    }
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep me");
}

#[test]
fn csv_states_zone() {
    let store = ReportStore::new(&named(monthly()));
    let request = export_request(
        "2026-11-01",
        "2026-11-30",
        ExportFormat::Csv,
        ReportKind::Salary,
    );
    let text = store.exports().preview(&request).unwrap().text.unwrap();
    assert!(text.contains("\nTime zone,Asia/Tehran (UTC+03:30)\n"));
}
