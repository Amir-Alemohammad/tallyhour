mod support;

use support::{utc, Fixture, HandPage, PdfBytes};
use tallyhour_export::types::{ExportFormat, FontWeight, Ink, ReportKind};
use tallyhour_export::writers::Exporter;

/// Content-stream operands of the inks: #1B1F22 and #4D565C fills, #D9DCDF stroke at 0.75 pt.
const TEXT_FILL: &str = "0.105882354 0.12156863 0.13333334 rg";
const MUTED_FILL: &str = "0.3019608 0.3372549 0.36078432 rg";
const RULE_STROKE: &str = "0.8509804 0.8627451 0.8745098 RG";
const RULE_WIDTH: &str = "0.75 w";

#[test]
fn a_pdf_is_produced_with_the_font_embedded() {
    let bytes = Exporter::write(
        ExportFormat::Pdf,
        &Fixture::spec().input(ReportKind::Salary, Fixture::all_options()),
    )
    .unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.trim_ascii_end().ends_with(b"%%EOF"));
    assert!(bytes.windows(9).any(|w| w == b"/FontFile"));
    assert!(
        bytes.len() < 150_000,
        "font is subset, got {} bytes",
        bytes.len()
    );
    assert_eq!(PdfBytes::page_count(&bytes), 1);
}

#[test]
fn the_document_title_and_creator_are_in_the_metadata() {
    let bytes = Exporter::write(
        ExportFormat::Pdf,
        &Fixture::spec().input(ReportKind::Summary, Fixture::defaults()),
    )
    .unwrap();
    assert!(PdfBytes::contains(&bytes, b"/Title(Summary report)"));
    assert!(PdfBytes::contains(&bytes, b"/Creator(Tallyhour)"));
}

#[test]
fn every_laid_out_page_is_rendered() {
    let fixture = Fixture::many_entries(120);
    let pages = Fixture::layout(&fixture, ReportKind::Detailed, Fixture::all_options());
    assert!(pages.len() > 1, "fixture must span pages");
    let bytes = Exporter::write(
        ExportFormat::Pdf,
        &fixture.input(ReportKind::Detailed, Fixture::all_options()),
    )
    .unwrap();
    assert!(PdfBytes::is_pdf(&bytes));
    assert_eq!(PdfBytes::page_count(&bytes), pages.len());
}

#[test]
fn an_empty_period_renders_one_page() {
    let bytes = Exporter::write(
        ExportFormat::Pdf,
        &Fixture::empty().input(ReportKind::Salary, Fixture::defaults()),
    )
    .unwrap();
    assert!(PdfBytes::is_pdf(&bytes));
    assert_eq!(PdfBytes::page_count(&bytes), 1);
}

/// R12: glyphs the bundled font lacks may print as boxes, but the PDF is still produced.
#[test]
fn persian_and_emoji_descriptions_still_render() {
    let fixture = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "گزارش 👋 − × €",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    let bytes = Exporter::write(
        ExportFormat::Pdf,
        &fixture.input(ReportKind::Detailed, Fixture::defaults()),
    )
    .unwrap();
    assert!(PdfBytes::is_pdf(&bytes));
    assert!(PdfBytes::contains(&bytes, b"/FontFile"));
    assert_eq!(PdfBytes::page_count(&bytes), 1);
}

#[test]
fn other_formats_match_their_writers() {
    let fixture = Fixture::spec();
    let csv = Exporter::write(
        ExportFormat::Csv,
        &fixture.input(ReportKind::Summary, Fixture::defaults()),
    )
    .unwrap();
    assert_eq!(
        csv[3..],
        *Fixture::csv(&fixture, ReportKind::Summary).as_bytes()
    );
    let json = Exporter::write(
        ExportFormat::Json,
        &fixture.input(ReportKind::Salary, Fixture::defaults()),
    )
    .unwrap();
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&json).unwrap(),
        Fixture::json(&fixture, ReportKind::Salary, Fixture::defaults())
    );
    let xlsx = Exporter::write(
        ExportFormat::Xlsx,
        &fixture.input(ReportKind::Weekly, Fixture::defaults()),
    )
    .unwrap();
    assert!(xlsx.starts_with(b"PK"));
}

#[test]
fn each_weight_embeds_its_own_face() {
    let bold = HandPage::render(
        vec![HandPage::text(
            FontWeight::Bold,
            Ink::Text,
            60.0,
            "Salary due",
        )],
        vec![],
    );
    assert_eq!(
        PdfBytes::base_fonts(&bold).into_iter().collect::<Vec<_>>(),
        ["NotoSans-Bold"]
    );
    let regular = HandPage::render(
        vec![HandPage::text(
            FontWeight::Regular,
            Ink::Text,
            60.0,
            "Worked hours",
        )],
        vec![],
    );
    assert_eq!(
        PdfBytes::base_fonts(&regular)
            .into_iter()
            .collect::<Vec<_>>(),
        ["NotoSans-Regular"]
    );
}

#[test]
fn texts_and_rules_are_drawn_in_their_ink() {
    let bytes = HandPage::render(
        vec![
            HandPage::text(FontWeight::Bold, Ink::Text, 60.0, "Salary due"),
            HandPage::text(
                FontWeight::Regular,
                Ink::Muted,
                80.0,
                "Nov 1 – Nov 30, 2026",
            ),
        ],
        vec![HandPage::rule(48.0, 300.0, Ink::Rule)],
    );
    assert_eq!(
        PdfBytes::base_fonts(&bytes).into_iter().collect::<Vec<_>>(),
        ["NotoSans-Bold", "NotoSans-Regular"]
    );
    let content = PdfBytes::inflated_streams(&bytes);
    for operands in [TEXT_FILL, MUTED_FILL, RULE_STROKE, RULE_WIDTH] {
        assert!(
            content.contains(operands),
            "{operands:?} missing from the content streams"
        );
    }
}

#[test]
fn a_zero_length_rule_is_skipped() {
    let bytes = HandPage::render(
        vec![HandPage::text(
            FontWeight::Regular,
            Ink::Muted,
            60.0,
            "Total",
        )],
        vec![HandPage::rule(100.0, 100.0, Ink::Rule)],
    );
    assert!(PdfBytes::is_pdf(&bytes));
    assert!(!PdfBytes::inflated_streams(&bytes).contains(RULE_STROKE));
}
