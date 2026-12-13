mod support;

use support::Fixture;
use tallyhour_export::types::{ExportFormat, ReportKind};
use tallyhour_export::writers::TextPreview;

#[test]
fn previews_per_format() {
    let f = Fixture::spec();
    let input = f.input(ReportKind::Summary, Fixture::defaults());
    assert_eq!(TextPreview::of(ExportFormat::Pdf, &input).unwrap(), None);
    assert!(TextPreview::of(ExportFormat::Csv, &input)
        .unwrap()
        .unwrap()
        .starts_with("Project,Entries,Hours,Decimal hours,Share\n"));
    assert!(TextPreview::of(ExportFormat::Json, &input)
        .unwrap()
        .unwrap()
        .starts_with("{\n  \"schema\": 1,"));
    let xlsx = TextPreview::of(ExportFormat::Xlsx, &input)
        .unwrap()
        .unwrap();
    assert!(xlsx.starts_with("[Summary]\nItem\tValue\nEmployee\tAlex Doe\n"));
    assert!(xlsx.contains(
        "\n\n[Projects]\nProject\tEntries\tHours\tDecimal hours\tShare\nNo project\t1\t82:10\t82.17\t54.5%\n"
    ));
}

#[test]
fn long_previews_are_capped_at_sixty_lines() {
    let f = Fixture::many_entries(120);
    let text = TextPreview::of(
        ExportFormat::Csv,
        &f.input(ReportKind::Detailed, Fixture::defaults()),
    )
    .unwrap()
    .unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!((lines.len(), *lines.last().unwrap()), (61, "…"));
}

#[test]
fn short_previews_are_left_whole() {
    let text = TextPreview::of(
        ExportFormat::Csv,
        &Fixture::spec().input(ReportKind::Detailed, Fixture::defaults()),
    )
    .unwrap()
    .unwrap();
    assert_eq!(text.lines().count(), 3);
    assert!(!text.contains('…'));
}

/// R13: the empty filler cells of a total row print blank, as in the PDF.
#[test]
fn excel_preview_prints_total_filler_cells_blank() {
    let text = TextPreview::of(
        ExportFormat::Xlsx,
        &Fixture::spec().input(ReportKind::Detailed, Fixture::defaults()),
    )
    .unwrap()
    .unwrap();
    assert!(text.contains("\n[Entries]\nDate\tStart\tEnd\tDuration\t"));
    assert!(text.contains("\nTotal\t\t\t150:45\t150.75\t\t\t\t\n"));
    assert!(!text.contains("Total\t—"));
}
