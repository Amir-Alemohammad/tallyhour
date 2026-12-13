mod support;

use support::d;
use tallyhour_core::types::Period;
use tallyhour_export::file_name::ExportFileName;
use tallyhour_export::types::{ExportFormat, ReportKind};

#[test]
fn file_name_follows_the_spec() {
    let nov = Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(
        ExportFileName::of(ReportKind::Salary, &nov, ExportFormat::Pdf),
        "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf"
    );
    assert_eq!(
        ExportFileName::of(ReportKind::Summary, &nov, ExportFormat::Xlsx),
        "tallyhour-summary-2026-11-01_2026-11-30.xlsx"
    );
    let week = Period::new(d(2026, 12, 7), d(2026, 12, 13)).unwrap();
    assert_eq!(
        ExportFileName::of(ReportKind::Weekly, &week, ExportFormat::Csv),
        "tallyhour-weekly-2026-12-07_2026-12-13.csv"
    );
}
