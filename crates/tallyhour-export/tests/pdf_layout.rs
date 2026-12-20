mod support;

use std::collections::BTreeSet;

use skrifa::{FontRef, MetadataProvider};
use support::{utc, ChartLabels, Fixture, LaidText, PaddedDocument};
use tallyhour_core::types::report::{GroupBy, WeeklyMatrix};
use tallyhour_export::constants::{
    BODY_SIZE, CELL_PADDING, CHART_BAR_AREA, CHART_BAR_MAX_WIDTH, CHART_LABEL_GAP,
    CHART_LABEL_LINE, CHART_MAX_BARS, CONTENT_WIDTH, DUE_BASELINE, DUE_ROW_HEIGHT, DUE_RULE_WIDTH,
    DUE_SIZE, MARGIN, PAGE_WIDTH, SMALL_SIZE,
};
use tallyhour_export::document::DocumentBuilder;
use tallyhour_export::pdf::{PageLayout, PdfFonts, TextFit};
use tallyhour_export::types::{ExportOptions, FontWeight, Ink, ReportKind};

const PAGE_HEIGHT: f32 = 841.89;
const BOTTOM: f32 = PAGE_HEIGHT - 48.0;

#[test]
fn one_page_statement_in_spec_order() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    assert_eq!(pages.len(), 1);
    for text in [
        "Salary statement",
        "Nov 1 – Nov 30, 2026",
        "Alex Doe",
        "To: Sam Lee",
        "HOURS",
        "PAY",
        "Salary due",
        "$2,703.10",
        "Employee signature",
        "Manager approval",
        "Made with Tallyhour · rate $17.93/h · exact times",
        "Page 1 of 1",
    ] {
        assert!(LaidText::find(&pages, text).is_some(), "missing {text}");
    }
    let y = |t: &str| LaidText::find(&pages, t).unwrap().1.y;
    let order = [
        "Salary statement",
        "HOURS",
        "Required hours",
        "PAY",
        "Salary due",
        "PROJECT",
        "Employee signature",
    ];
    for pair in order.windows(2) {
        assert!(y(pair[0]) < y(pair[1]), "{} before {}", pair[0], pair[1]);
    }
}

#[test]
fn durations_print_as_hours_and_minutes() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    for text in [
        "145h 00m",
        "+5h 45m",
        "Overtime pay (5h 45m × 1×)",
        "82h 10m",
    ] {
        assert!(LaidText::find(&pages, text).is_some(), "missing {text}");
    }
    assert!(LaidText::find(&pages, "145:00").is_none());
}

#[test]
fn the_pay_settings_are_not_printed() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    for text in ["PAY SETTINGS USED", "Overtime multiplier", "Rounding"] {
        assert!(LaidText::find(&pages, text).is_none(), "printed {text}");
    }
}

#[test]
fn right_aligned_amounts_end_at_the_margin() {
    let fonts = PdfFonts::load().unwrap();
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    let (_, total) = LaidText::find(&pages, "$2,703.10").unwrap();
    let right = total.x + fonts.width(&total.text, total.size, total.weight);
    assert!((right - (595.28 - 48.0 - 4.0)).abs() < 0.5);
}

#[test]
fn long_entry_lists_break_pages_and_repeat_the_header() {
    let f = Fixture::many_entries(120);
    let pages = Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults());
    assert!(pages.len() >= 3);
    for page in &pages {
        if page.texts.iter().any(|t| t.text.starts_with("Entry ")) {
            assert!(
                page.texts.iter().any(|t| t.text == "DESCRIPTION"),
                "header repeated"
            );
        }
        assert!(page
            .texts
            .iter()
            .filter(|t| !t.text.starts_with("Made with") && !t.text.starts_with("Page "))
            .all(|t| t.y <= BOTTOM));
    }
    assert!(LaidText::find(&pages, &format!("Page {n} of {n}", n = pages.len())).is_some());
}

#[test]
fn every_printed_row_has_one_rule_under_it_plus_the_header_rule() {
    let pages = Fixture::layout(
        &Fixture::many_entries(10),
        ReportKind::Detailed,
        ExportOptions {
            salary: false,
            groups: false,
            entries: true,
            signature: false,
        },
    );
    assert_eq!(pages.len(), 1);
    let rows = 10; // entries plus the Total row, less the last row
    let header = 1;
    let rules = pages[0]
        .rules
        .iter()
        .filter(|rule| rule.ink == Ink::Rule)
        .count();
    assert_eq!(rules, rows + header);
}

#[test]
fn every_entry_is_printed_once_in_order() {
    let pages = Fixture::layout(
        &Fixture::many_entries(120),
        ReportKind::Detailed,
        Fixture::defaults(),
    );
    let printed: Vec<String> = pages
        .iter()
        .flat_map(|page| page.texts.iter())
        .filter(|t| t.text.starts_with("Entry "))
        .map(|t| t.text.clone())
        .collect();
    let mut ids: Vec<i64> = (1..=120).collect();
    ids.sort_by_key(|i| (1 + i % 30, *i));
    let expected: Vec<String> = ids.iter().map(|i| format!("Entry {i}")).collect();
    assert_eq!(printed, expected);
    let unique: BTreeSet<&String> = printed.iter().collect();
    assert_eq!(unique.len(), 120);
}

#[test]
fn no_page_ends_with_a_table_header() {
    for n in 1..=70 {
        let pages = Fixture::layout(
            &Fixture::many_entries_grouped(n, GroupBy::Description),
            ReportKind::Detailed,
            Fixture::all_options(),
        );
        for (index, page) in pages.iter().enumerate() {
            let body: Vec<_> = page.texts.iter().filter(|t| t.y <= BOTTOM).collect();
            let last = body.iter().map(|t| t.y).fold(f32::MIN, f32::max);
            let header_last = body.iter().any(|t| {
                t.y == last && t.weight == FontWeight::Bold && t.ink == Ink::Muted && t.size == 9.0
            });
            assert!(
                !header_last,
                "{n} entries: page {} ends with a header",
                index + 1
            );
        }
    }
}

#[test]
fn text_narrower_than_the_ellipsis_is_empty() {
    let fonts = PdfFonts::load().unwrap();
    let ellipsis = fonts.width("…", 9.0, FontWeight::Regular);
    assert_eq!(
        TextFit::fit(&fonts, "Hello", 9.0, FontWeight::Regular, ellipsis - 0.1),
        ""
    );
    assert_eq!(
        TextFit::fit(&fonts, "Hello", 9.0, FontWeight::Regular, ellipsis),
        "…"
    );
}

#[test]
fn a_long_footer_stops_before_the_page_number() {
    let fonts = PdfFonts::load().unwrap();
    let f = Fixture::spec();
    let mut doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    doc.footer = "Made with Tallyhour · ".repeat(20);
    let pages = PageLayout::lay_out(&doc, &fonts);
    let footer = pages[0]
        .texts
        .iter()
        .find(|t| t.text.starts_with("Made with"))
        .unwrap();
    let (_, number) = LaidText::find(&pages, "Page 1 of 1").unwrap();
    assert!(footer.text.ends_with('…'));
    assert!(footer.x + fonts.width(&footer.text, footer.size, footer.weight) < number.x);
    let right = number.x + fonts.width(&number.text, number.size, number.weight);
    assert!((right - (595.28 - 48.0)).abs() < 0.01);
}

#[test]
fn long_descriptions_are_cut_to_their_column() {
    let fonts = PdfFonts::load().unwrap();
    let long = "Refactor ".repeat(40);
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            &long,
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    let pages = Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults());
    let cut = pages[0]
        .texts
        .iter()
        .find(|t| t.text.starts_with("Refactor"))
        .unwrap();
    assert!(cut.text.ends_with('…'));
    assert!(fonts.width(&cut.text, cut.size, cut.weight) <= (595.28 - 96.0) * 0.44 - 8.0 + 0.01);
}

#[test]
fn newlines_print_as_spaces() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "Line one\nLine two",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    let pages = Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults());
    assert!(LaidText::find(&pages, "Line one Line two").is_some());
}

#[test]
fn the_signature_block_stays_together() {
    for n in 30..=70 {
        let pages = Fixture::layout(
            &Fixture::many_entries(n),
            ReportKind::Salary,
            Fixture::all_options(),
        );
        let (left_page, left) = LaidText::find(&pages, "Employee signature").unwrap();
        let (right_page, _) = LaidText::find(&pages, "Manager approval").unwrap();
        assert_eq!(left_page, right_page, "{n} entries");
        assert!(left.y <= BOTTOM);
        let lines: Vec<_> = pages[left_page]
            .rules
            .iter()
            .filter(|rule| rule.y < left.y && left.y - rule.y < 20.0)
            .collect();
        assert_eq!(lines.len(), 2, "two signature lines above the labels");
    }
}

#[test]
fn an_empty_period_is_one_page_with_the_signature() {
    let pages = Fixture::layout(&Fixture::empty(), ReportKind::Salary, Fixture::defaults());
    assert_eq!(pages.len(), 1);
    assert!(LaidText::find(&pages, "Employee signature").is_some());
    assert!(LaidText::find(&pages, "Page 1 of 1").is_some());
}

#[test]
fn text_outside_the_font_does_not_panic() {
    let f = Fixture::with(
        Fixture::spec_settings(),
        vec![Fixture::entry(
            1,
            None,
            &[],
            "گزارش ماهانه 👋",
            utc(2026, 11, 2, 8, 0),
            60,
        )],
    );
    assert_eq!(
        Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults()).len(),
        1
    );
    let fonts = PdfFonts::load().unwrap();
    assert!(fonts.width("👋", 9.0, FontWeight::Regular) > 0.0);
}

#[test]
fn the_license_header_quotes_the_font_copyright() {
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/");
    let license = std::fs::read_to_string(format!("{assets}OFL.txt")).unwrap();
    let header = license.lines().next().unwrap();
    for file in ["NotoSans-Regular.ttf", "NotoSans-Bold.ttf"] {
        let bytes = std::fs::read(format!("{assets}{file}")).unwrap();
        let font = FontRef::new(&bytes).unwrap();
        let copyright = font
            .localized_strings(skrifa::string::StringId::COPYRIGHT_NOTICE)
            .english_or_first()
            .unwrap()
            .to_string();
        assert_eq!(copyright, "Copyright 2015 Google LLC. All Rights Reserved.");
        assert!(header.contains(&copyright), "{header}");
    }
    assert!(license
        .contains("This Font Software is licensed under the SIL Open Font License, Version 1.1."));
}

#[test]
fn the_due_row_prints_large_with_a_thick_rule_above() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    let amount = LaidText::row_value(&pages, "Salary due", 0).unwrap();
    assert_eq!((amount.text.as_str(), amount.size), ("$2,703.10", DUE_SIZE));
    assert_eq!(amount.weight, FontWeight::Bold);
    let (_, label) = LaidText::find(&pages, "Salary due").unwrap();
    assert_eq!(label.size, BODY_SIZE);
    assert_eq!(label.weight, FontWeight::Bold);
    let thick: Vec<_> = pages[0]
        .rules
        .iter()
        .filter(|r| r.width == DUE_RULE_WIDTH)
        .collect();
    assert_eq!(thick.len(), 1);
    assert_eq!(thick[0].ink, Ink::Strong);
    let top = thick[0].y;
    assert!((label.y - top - DUE_BASELINE).abs() < 0.01);
    let faint_between = pages[0]
        .rules
        .iter()
        .filter(|r| r.ink == Ink::Rule && r.y > top - 18.0 && r.y < label.y)
        .count();
    assert_eq!(faint_between, 0, "no double line above the due row");
}

#[test]
fn an_extra_month_prints_the_difference_in_amber() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::defaults());
    let difference = LaidText::row_value(&pages, "Worked hours", 1).unwrap();
    assert!(difference.text.starts_with('+'), "{}", difference.text);
    assert_eq!(difference.ink, Ink::Extra);
}

#[test]
fn a_missing_month_prints_the_difference_in_red() {
    let entries = vec![Fixture::entry(
        1,
        None,
        &[],
        "",
        utc(2026, 11, 2, 8, 0),
        100 * 60,
    )];
    let f = Fixture::with(Fixture::spec_settings(), entries);
    let pages = Fixture::layout(&f, ReportKind::Salary, Fixture::defaults());
    let difference = LaidText::row_value(&pages, "Worked hours", 1).unwrap();
    assert_eq!(difference.ink, Ink::Missing);
}

#[test]
fn a_missing_month_prints_a_minus_the_font_has() {
    let entries = vec![Fixture::entry(
        1,
        None,
        &[],
        "",
        utc(2026, 11, 2, 8, 0),
        100 * 60,
    )];
    let f = Fixture::with(Fixture::spec_settings(), entries);
    let pages = Fixture::layout(&f, ReportKind::Salary, Fixture::defaults());
    let difference = LaidText::row_value(&pages, "Worked hours", 1).unwrap();
    assert!(difference.text.starts_with('-'), "{}", difference.text);
    let fonts = PdfFonts::load().unwrap();
    for placed in pages.iter().flat_map(|page| &page.texts) {
        for ch in placed.text.chars() {
            assert!(
                fonts.covers(ch, placed.weight),
                "{ch:?} in {:?} has no glyph",
                placed.text
            );
        }
    }
    let right = PAGE_WIDTH - MARGIN - CELL_PADDING;
    let end = difference.x + fonts.width(&difference.text, difference.size, difference.weight);
    assert!((end - right).abs() < 0.01, "ends at {end}, not {right}");
}

#[test]
fn an_even_month_prints_the_difference_in_plain_ink() {
    let entries = vec![Fixture::entry(
        1,
        None,
        &[],
        "",
        utc(2026, 11, 2, 8, 0),
        145 * 60,
    )];
    let f = Fixture::with(Fixture::spec_settings(), entries);
    let pages = Fixture::layout(&f, ReportKind::Salary, Fixture::defaults());
    let difference = LaidText::row_value(&pages, "Worked hours", 1).unwrap();
    assert_eq!(difference.ink, Ink::Text);
}

#[test]
fn section_titles_and_headers_are_small_uppercase() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    for text in ["HOURS", "PAY", "PROJECT"] {
        let (_, placed) = LaidText::find(&pages, text).unwrap_or_else(|| panic!("no {text}"));
        assert_eq!(
            (placed.size, placed.weight, placed.ink),
            (8.0, FontWeight::Bold, Ink::Muted),
            "{text}"
        );
    }
}

#[test]
fn the_due_row_never_splits_from_its_rule() {
    let fonts = PdfFonts::load().unwrap();
    let mut on_later_page = false;
    for rows in 0..70 {
        let pages = PageLayout::lay_out(&PaddedDocument::before_pay(rows), &fonts);
        let (page, label) = LaidText::find(&pages, "Salary due").unwrap();
        on_later_page |= page > 0;
        let thick = pages[page].rules.iter().find(|r| r.width == DUE_RULE_WIDTH);
        let thick = thick.unwrap_or_else(|| panic!("{rows} rows: no thick rule on page {page}"));
        assert!(thick.y < label.y, "{rows} rows");
        assert!(
            thick.y + DUE_ROW_HEIGHT <= BOTTOM,
            "{rows} rows: row overflows"
        );
    }
    assert!(
        on_later_page,
        "the sweep never pushed the due row to page 2"
    );
}

const WEEK_MINUTES: [i64; 4] = [600, 0, 1200, 300];

#[test]
fn weekly_pdf_draws_one_bar_per_week() {
    let pages = Fixture::layout(
        &Fixture::weekly(&WEEK_MINUTES),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    let boxes = &pages[0].boxes;
    assert_eq!(boxes.len(), 3);
    assert!(boxes.iter().all(|placed| placed.ink == Ink::Bar));
    let tallest = 1200.0;
    for (placed, minutes) in boxes.iter().zip([600.0, 1200.0, 300.0]) {
        let expected = CHART_BAR_AREA * minutes / tallest;
        assert!((placed.height - expected).abs() < 0.01, "{minutes}");
    }
    assert!((boxes[1].height - CHART_BAR_AREA).abs() < 0.01);
    assert!(boxes.windows(2).all(|pair| pair[0].x < pair[1].x));
    for text in [
        "Nov 2–8",
        "Nov 9–15",
        "Nov 16–22",
        "Nov 23–29",
        "10h 00m",
        "0h 00m",
        "20h 00m",
        "5h 00m",
        "Total",
        "35h 00m",
    ] {
        assert!(LaidText::find(&pages, text).is_some(), "missing {text}");
    }
    assert!(LaidText::find(&pages, "WEEK").is_none());
}

#[test]
fn the_chart_has_a_small_uppercase_title_above_the_bars() {
    let pages = Fixture::layout(
        &Fixture::weekly(&WEEK_MINUTES),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    let (page, title) = LaidText::find(&pages, "HOURS BY WEEK").unwrap();
    assert_eq!(
        (title.size, title.weight, title.ink),
        (8.0, FontWeight::Bold, Ink::Muted)
    );
    assert_eq!(page, 0);
    assert!(title.y < pages[0].boxes[0].y);
}

#[test]
fn bars_sit_on_the_base_line_under_their_value() {
    let pages = Fixture::layout(
        &Fixture::weekly(&WEEK_MINUTES),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    let page = &pages[0];
    let base = page.boxes[0].y + page.boxes[0].height;
    assert!(page
        .boxes
        .iter()
        .all(|b| (b.y + b.height - base).abs() < 0.01));
    assert!(page
        .rules
        .iter()
        .any(|r| (r.y - base).abs() < 0.01 && r.ink == Ink::Rule));
    let (_, value) = LaidText::find(&pages, "20h 00m").unwrap();
    assert!(value.y < page.boxes[1].y);
    let (_, week) = LaidText::find(&pages, "Nov 9–15").unwrap();
    assert!(week.y > base);
    let middle = page.boxes[1].x + page.boxes[1].width / 2.0;
    let fonts = PdfFonts::load().unwrap();
    let centre = value.x + fonts.width("20h 00m", value.size, value.weight) / 2.0;
    assert!((centre - middle).abs() < 0.01);
}

#[test]
fn a_single_week_fills_the_area() {
    let pages = Fixture::layout(
        &Fixture::weekly(&[90]),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    assert_eq!(pages[0].boxes.len(), 1);
    assert!((pages[0].boxes[0].height - CHART_BAR_AREA).abs() < 0.01);
    assert!(pages[0].boxes[0].width <= CHART_BAR_MAX_WIDTH);
}

#[test]
fn zero_weeks_draw_no_bars() {
    let pages = Fixture::layout(
        &Fixture::weekly(&[0, 0]),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    assert!(pages[0].boxes.is_empty());
    let values = pages[0]
        .texts
        .iter()
        .filter(|t| t.text == "0h 00m" && t.size == SMALL_SIZE && t.ink == Ink::Muted)
        .count();
    assert_eq!(values, 2, "one label per week");
}

#[test]
fn fourteen_weeks_print_the_table() {
    let pages = Fixture::layout(
        &Fixture::weekly(&[60; 14]),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    assert!(pages.iter().all(|page| page.boxes.is_empty()));
    assert!(LaidText::find(&pages, "WEEK").is_some());
    assert!(LaidText::find(&pages, "HOURS BY WEEK").is_none());
}

#[test]
fn the_chart_never_splits() {
    let fonts = PdfFonts::load().unwrap();
    let mut on_later_page = false;
    for rows in 0..45 {
        let document = PaddedDocument::before_chart(rows, &WEEK_MINUTES);
        let pages = PageLayout::lay_out(&document, &fonts);
        let (page, _) = LaidText::find(&pages, "Nov 2–8").unwrap();
        on_later_page |= page > 0;
        assert_eq!(
            LaidText::find(&pages, "HOURS BY WEEK").unwrap().0,
            page,
            "{rows} rows: title apart from the chart"
        );
        assert_eq!(pages[page].boxes.len(), 3, "{rows} rows");
        assert_eq!(
            LaidText::find(&pages, "20h 00m").unwrap().0,
            page,
            "{rows} rows"
        );
        let total = pages[page]
            .texts
            .iter()
            .rfind(|t| t.text == "Total")
            .unwrap();
        assert!(
            total.y > pages[page].boxes[0].y && total.y <= BOTTOM,
            "{rows} rows"
        );
        assert!(pages[page].boxes.iter().all(|b| b.y + b.height <= BOTTOM));
    }
    assert!(on_later_page, "the sweep never pushed the chart to page 2");
}

#[test]
fn thirteen_week_labels_wrap_without_ellipsis() {
    let minutes = [600; 13];
    let pages = Fixture::layout(
        &Fixture::weekly(&minutes),
        ReportKind::Weekly,
        Fixture::defaults(),
    );
    let fonts = PdfFonts::load().unwrap();
    let base = pages[0].boxes[0].y + pages[0].boxes[0].height;
    let labels = ChartLabels::on(&pages[0]);
    let wrapped = labels.iter().filter(|t| t.text.ends_with('–')).count();
    assert!(wrapped > 0, "no label needed to wrap");
    ChartLabels::assert_whole_and_apart(
        &pages[0],
        &fonts,
        [
            base + CHART_LABEL_GAP,
            base + CHART_LABEL_GAP + CHART_LABEL_LINE,
        ],
        "13 weeks",
    );
    let first = Fixture::weekly(&minutes);
    let weekly = &first.report.weekly;
    for (index, week) in weekly.columns.iter().enumerate() {
        let center = MARGIN + CONTENT_WIDTH / CHART_MAX_BARS as f32 * (index as f32 + 0.5);
        let joined: String = labels
            .iter()
            .filter(|t| {
                let middle = t.x + fonts.width(&t.text, t.size, t.weight) / 2.0;
                (middle - center).abs() < 0.01
            })
            .map(|t| t.text.as_str())
            .collect();
        assert_eq!(joined.replace(' ', ""), week.label.replace(' ', ""));
    }
}

#[test]
fn thirteen_week_labels_fit_from_every_month() {
    let fonts = PdfFonts::load().unwrap();
    for month in 1..=12 {
        let first = Fixture::first_monday(2026, month);
        let pages = Fixture::layout(
            &Fixture::weekly_from(first, &[600; 13]),
            ReportKind::Weekly,
            Fixture::defaults(),
        );
        let base = pages[0].boxes[0].y + pages[0].boxes[0].height;
        ChartLabels::assert_whole_and_apart(
            &pages[0],
            &fonts,
            [
                base + CHART_LABEL_GAP,
                base + CHART_LABEL_GAP + CHART_LABEL_LINE,
            ],
            &format!("13 weeks from {first}"),
        );
    }
}

#[test]
fn no_weeks_print_the_table_without_a_chart() {
    let mut fixture = Fixture::spec();
    fixture.report.weekly = WeeklyMatrix {
        columns: vec![],
        rows: vec![],
        totals: vec![],
        total: 0,
    };
    let pages = Fixture::layout(&fixture, ReportKind::Weekly, Fixture::defaults());
    assert!(pages.iter().all(|page| page.boxes.is_empty()));
    assert!(LaidText::find(&pages, "WEEK").is_some());
}
