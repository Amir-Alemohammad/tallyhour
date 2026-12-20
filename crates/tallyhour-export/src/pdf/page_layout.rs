use crate::constants::{
    BODY_SIZE, CELL_PADDING, CHART_HEIGHT, CONTENT_WIDTH, FILTERS_PREFIX, HEADER_GAP,
    HEADER_KEEP_HEIGHT, HEADER_LINE_HEIGHT, HEADER_RIGHT_SHARE, MANAGER_PREFIX, MARGIN, PAGE_WIDTH,
    ROW_HEIGHT, SECTION_GAP, SECTION_TITLE_HEIGHT, SIGNATURE_EMPLOYEE, SIGNATURE_GAP,
    SIGNATURE_HEIGHT, SIGNATURE_LABEL_Y, SIGNATURE_LINE_Y, SIGNATURE_MANAGER, SIGNATURE_TOP_GAP,
    SMALL_SIZE, TITLE_LINE_HEIGHT, TITLE_SIZE,
};
use crate::pdf::{ChartLayout, PageFlow, PdfFonts, TableLayout, TextFit};
use crate::types::{Align, ExportDocument, FontWeight, Ink, LaidPage, Section, TextStyle};

/// Lays an export document out on A4 pages: header, sections, signature and footer.
pub struct PageLayout;

impl PageLayout {
    pub fn lay_out(doc: &ExportDocument, fonts: &PdfFonts) -> Vec<LaidPage> {
        let mut flow = PageFlow::new(fonts);
        Self::header(&mut flow, doc);
        for section in doc.printed_sections() {
            Self::section(&mut flow, section);
        }
        if doc.signature {
            Self::signature(&mut flow);
        }
        flow.finish(&doc.footer)
    }

    /// Title, period, time zone and filters on the left; employee and `To: {manager}` on the right.
    fn header(flow: &mut PageFlow, doc: &ExportDocument) {
        let top = flow.y();
        let side = CONTENT_WIDTH * HEADER_RIGHT_SHARE;
        let main = CONTENT_WIDTH - side;
        let title = TextStyle {
            size: TITLE_SIZE,
            weight: FontWeight::Bold,
            ink: Ink::Text,
        };
        Self::line(flow, Align::Left, top + TITLE_SIZE, title, &doc.title, main);
        let mut left = vec![doc.period_label.clone(), doc.zone_label.clone()];
        left.extend(
            doc.filters
                .as_ref()
                .map(|filters| format!("{FILTERS_PREFIX}{filters}")),
        );
        let mut right = Vec::new();
        if !doc.employee.is_empty() {
            right.push(doc.employee.clone());
        }
        if !doc.manager.is_empty() {
            right.push(format!("{MANAGER_PREFIX}{}", doc.manager));
        }
        let left_bottom = Self::stack(flow, Align::Left, top + TITLE_LINE_HEIGHT, &left, main);
        let right_bottom = Self::stack(flow, Align::Right, top, &right, side);
        flow.advance(left_bottom.max(right_bottom) - top + HEADER_GAP);
    }

    /// Muted lines one under another from `top`, each cut to `max_width`; returns their bottom.
    fn stack(flow: &mut PageFlow, align: Align, top: f32, lines: &[String], max_width: f32) -> f32 {
        let mut y = top;
        for text in lines {
            Self::line(flow, align, y + BODY_SIZE, Self::muted(), text, max_width);
            y += HEADER_LINE_HEIGHT;
        }
        y
    }

    /// One header line against the left or right margin.
    fn line(
        flow: &mut PageFlow,
        align: Align,
        baseline: f32,
        style: TextStyle,
        text: &str,
        max_width: f32,
    ) {
        let fitted = TextFit::fit(flow.fonts(), text, style.size, style.weight, max_width);
        match align {
            Align::Left => flow.text(MARGIN, baseline, style, fitted),
            Align::Right => flow.text_right(PAGE_WIDTH - MARGIN, baseline, style, fitted),
        }
    }

    fn section(flow: &mut PageFlow, section: &Section) {
        if let Some(title) = &section.print_title {
            flow.ensure(SECTION_TITLE_HEIGHT + Self::first_lines(section));
            let baseline = flow.y() + SMALL_SIZE;
            let style = TextStyle::label();
            let fitted = TextFit::fit(
                flow.fonts(),
                &title.to_uppercase(),
                style.size,
                style.weight,
                CONTENT_WIDTH - CELL_PADDING,
            );
            flow.text(MARGIN + CELL_PADDING, baseline, style, fitted);
            flow.advance(SECTION_TITLE_HEIGHT);
        }
        match &section.print_chart {
            Some(chart) => ChartLayout::place(flow, chart),
            None => TableLayout::place(flow, &section.printed(), section.print_header),
        }
        flow.advance(SECTION_GAP);
    }

    /// The lines a print title is kept with: the whole chart, the header and first row, or the first row.
    fn first_lines(section: &Section) -> f32 {
        if section.print_chart.is_some() {
            CHART_HEIGHT
        } else if section.print_header {
            HEADER_KEEP_HEIGHT
        } else {
            ROW_HEIGHT
        }
    }

    /// Two signature lines side by side with their labels under them, never split across pages.
    fn signature(flow: &mut PageFlow) {
        flow.ensure(SIGNATURE_TOP_GAP + SIGNATURE_HEIGHT);
        flow.advance(SIGNATURE_TOP_GAP);
        let width = (CONTENT_WIDTH - SIGNATURE_GAP) / 2.0;
        let line = flow.y() + SIGNATURE_LINE_Y;
        let label = flow.y() + SIGNATURE_LABEL_Y;
        for (x, text) in [
            (MARGIN, SIGNATURE_EMPLOYEE),
            (MARGIN + width + SIGNATURE_GAP, SIGNATURE_MANAGER),
        ] {
            flow.rule(x, x + width, line, Ink::Faint);
            flow.text(x, label, Self::muted(), text.to_string());
        }
        flow.advance(SIGNATURE_HEIGHT);
    }

    fn muted() -> TextStyle {
        TextStyle {
            size: BODY_SIZE,
            weight: FontWeight::Regular,
            ink: Ink::Muted,
        }
    }
}
