mod support;

use std::path::PathBuf;

use support::{Fixture, PdfBytes};
use tallyhour_export::types::{ExportFormat, ReportKind};
use tallyhour_export::writers::Exporter;

/// Writes one sample per format into `$TALLYHOUR_SAMPLES_DIR` for the owner check (Task 15).
#[test]
#[ignore = "writes sample files; run with TALLYHOUR_SAMPLES_DIR set"]
fn write_samples() {
    let dir = PathBuf::from(
        std::env::var("TALLYHOUR_SAMPLES_DIR").expect("TALLYHOUR_SAMPLES_DIR is not set"),
    );
    let fixture = Fixture::spec();
    let samples = [
        (
            "salary.pdf",
            ExportFormat::Pdf,
            ReportKind::Salary,
            Fixture::all_options(),
        ),
        (
            "summary.xlsx",
            ExportFormat::Xlsx,
            ReportKind::Summary,
            Fixture::defaults(),
        ),
        (
            "detailed.csv",
            ExportFormat::Csv,
            ReportKind::Detailed,
            Fixture::defaults(),
        ),
        (
            "salary.json",
            ExportFormat::Json,
            ReportKind::Salary,
            Fixture::all_options(),
        ),
    ];
    for (name, format, kind, options) in samples {
        let path = dir.join(name);
        std::fs::write(
            &path,
            Exporter::write(format, &fixture.input(kind, options)).unwrap(),
        )
        .unwrap();
        let written = std::fs::read(&path).unwrap();
        assert!(!written.is_empty(), "{name} is empty");
        if format == ExportFormat::Pdf {
            assert!(PdfBytes::is_pdf(&written), "{name} is not a PDF");
        }
    }
}
