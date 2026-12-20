# Weekly Chart Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the week table in the Weekly report PDF and its preview with a bar chart.

**Architecture:** The weekly `Section` carries an optional `print_chart: Option<WeekChart>` built from `WeeklyMatrix`. The PDF layout draws a chart section with a new `ChartLayout` that places filled bars (`PlacedBox`, rendered by krilla as filled rectangles), value and week labels and a total line. The Tauri preview mapper sends the same chart as `PreviewChart`, and `PagePreview.svelte` draws it with plain HTML/CSS bars.

**Tech Stack:** Rust (krilla), ts-rs, Svelte 5 + TypeScript, vitest.

**Spec:** `docs/superpowers/specs/2026-12-20-tallyhour-weekly-chart-design.md`

## Global Constraints

- Only the Weekly report's PDF and preview change; Excel, CSV and JSON keep their tables; numbers unchanged.
- Bar ink `#7D93E8`; base line ink = the existing rule ink `#EEF0F2`; value and week labels 8 pt regular muted; total line bold body size, `Total` left, period total right.
- Bar height proportional to week minutes, tallest week = full bar area; zero week: no bar, label `0:00`.
- More than 13 weeks (`CHART_MAX_BARS = 13`): no chart, the week table prints as today.
- The chart block never splits across pages.
- Clean code (hard rule): constants in `constants/`, types in `types/`, one responsibility per file, helpers in classes/private methods, no free helper functions in test files.
- Tests one file at a time (`--test-threads=1`; vitest one file, judged by exit code). `free -m` before builds; `CARGO_BUILD_JOBS=2`.

## Review Focus

1. One-week period (single bar): bar fills the area, labels centred, no division issues. Test in Task 1.
2. All weeks zero hours: no bars, no division by zero, every label `0:00`. Test in Task 1.
3. 14 weeks: falls back to the table in both PDF and preview. Tests in Tasks 1 and 2.
4. Chart near the page bottom moves whole to the next page. Test in Task 1.
5. Preview bar heights match the PDF proportions (percent of tallest). Test in Task 2.

---

### Task 1: Week chart in the model and the PDF

**Files:**
- Create: `crates/tallyhour-export/src/types/week_chart.rs`, `crates/tallyhour-export/src/pdf/chart_layout.rs`
- Modify: `src/types/section.rs` (new field), `src/types/pdf_page.rs` (`PlacedBox`, `LaidPage.boxes`, `Ink::Bar`), `src/types/mod.rs`, `src/constants/pdf.rs`, `src/document/weekly_section.rs`, every other `Section { … }` constructor (`print_chart: None`), `src/pdf/page_layout.rs`, `src/pdf/page_flow.rs` (box placing), `src/pdf/renderer.rs` (fill boxes before rules and text), `src/pdf/mod.rs`
- Test: `crates/tallyhour-export/tests/pdf_layout.rs`, `tests/document.rs`, `tests/pdf_writer.rs` if it counts operators

**Interfaces:**
- Produces: `WeekChart { bars: Vec<WeekBar>, total_minutes: i64 }`, `WeekBar { label: String, minutes: i64 }`, `WeekChart::tallest(&self) -> i64`; `Section.print_chart: Option<WeekChart>` (Some only for the weekly section with 1..=13 weeks; then `print_table` stays the week list for the fallback/other writers); `PlacedBox { x: f32, y: f32, width: f32, height: f32, ink: Ink }`; `LaidPage.boxes: Vec<PlacedBox>`; `Ink::Bar`; `PageFlow::fill_box(x, y, width, height, ink)`; `ChartLayout::place(flow: &mut PageFlow, chart: &WeekChart)`.
- Constants: `CHART_MAX_BARS = 13`, `CHART_BAR_AREA = 140.0` (pt, height of the tallest bar), `CHART_VALUE_GAP = 4.0`, `CHART_LABEL_GAP = 12.0`, `CHART_BAR_SHARE = 0.56` (bar width as share of each slot), `CHART_BAR_MAX_WIDTH = 44.0`, `INK_BAR = [0x7D, 0x93, 0xE8]`. Total chart block height (value labels + bar area + week labels + total line) is a derived constant used for `ensure`.

- [ ] **Step 1: Tests**
  - document.rs `weekly_section_carries_a_chart`: Weekly report over Nov 11–Dec 10 style data gives `print_chart` with one bar per week in order, labels equal the week list labels, minutes equal the week totals, `total_minutes` = period total.
  - document.rs `long_periods_have_no_chart`: 14 weeks gives `print_chart: None`.
  - pdf_layout.rs `weekly_pdf_draws_one_bar_per_week`: Weekly PDF has `boxes.len()` == number of non-zero weeks, all `Ink::Bar`; heights proportional (tallest == 140.0, others = 140 × minutes / tallest within 0.01); bars left to right in week order; each week label and value label present; `Total` and the total present; the old `WEEK` header is absent.
  - pdf_layout.rs `a_single_week_fills_the_area` and `zero_weeks_draw_no_bars` (all labels `0:00`, no panic).
  - pdf_layout.rs `fourteen_weeks_print_the_table`: no boxes, `WEEK` header present.
  - pdf_layout.rs `the_chart_never_splits`: chart pushed near the bottom (use the existing `PaddedDocument` support) lands whole on page 2: every box and chart label on the same page, nothing below CONTENT_BOTTOM.
- [ ] **Step 2: Run each file alone; expect failures.**
- [ ] **Step 3: Implement.** Bars centred in equal slots across CONTENT_WIDTH; value label centred above its bar, week label centred under the base line; total line like a table total row (bold, `Total` at the cell padding, total right-aligned) under the chart. The renderer fills boxes (no stroke). Other report kinds unchanged.
- [ ] **Step 4: Run pdf_layout, pdf_writer, document, xlsx_writer, csv_writer, json_writer alone, then `cargo test -p tallyhour --test export_service -- --test-threads=1`; clippy -D warnings; fmt --check. Write a sample with `TALLYHOUR_SAMPLES_DIR=<scratch> cargo test -p tallyhour-export --test samples -- --ignored --test-threads=1` only if it already emits a weekly PDF; otherwise skip.**
- [ ] **Step 5: Commit** `feat(export): weekly PDF shows the weeks as a bar chart`

### Task 2: Week chart in the preview

**Files:**
- Modify: `src-tauri/src/types/export_preview.rs` (`PreviewChart`, `PreviewBar`, `PreviewTable.chart`), `src-tauri/src/views/export_preview_mapper.rs`, `ui/src/screens/reports/PagePreview.svelte` (maybe a new `WeekChart.svelte` child component), generated TS, `ui/src/test/ExportFixture.ts`, `ui/src/dev/MockExport.ts`, `ui/src/constants/mock.ts`
- Test: `src-tauri/tests/export_service.rs`, `ui/src/screens/reports/__tests__/PagePreview.test.ts` (or a new `WeekChart.test.ts`)

**Interfaces:**
- Consumes: `Section.print_chart: Option<WeekChart>` (Task 1).
- Produces: `PreviewBar { label: String, value: String, percent: u8 }` (percent of the tallest week, rounded, 0 for zero weeks), `PreviewChart { bars: Vec<PreviewBar>, total_label: String, total: String }`, `PreviewTable.chart: Option<PreviewChart>` (when Some, the table's rows are not drawn).

- [ ] **Step 1: Tests.** export_service `weekly_preview_is_a_chart`: Weekly preview's weekly table has `chart` with bars in week order, values like `27:10`, tallest `percent == 100`; 14-week period gives `chart: None`. UI test: a table with `chart` renders one bar element per week with `style.height` = `{percent}%`, the value and label texts, the total line, and no `<table>` rows for it.
- [ ] **Step 2: Run each alone; expect failures.**
- [ ] **Step 3: Implement** with `pnpm types`; bars `#7d93e8`, labels 8px muted `#4d565c`, base line `#eef0f2`, chart area about 110px tall, total line bold like the `.pt` total row. Update mocks so the dev Weekly preview shows a chart.
- [ ] **Step 4: Run export_service, the UI test files touched and every `ui/src/screens/reports/__tests__/*` file alone (exit codes), `pnpm types:check`, `pnpm lint`, clippy, fmt.**
- [ ] **Step 5: Commit** `feat(ui): weekly preview shows the bar chart`

### Task 3: Minus sign prints in the PDF

Found while checking the chart: missing hours print as `□2:50`. The bundled `NotoSans-Regular.ttf` and `NotoSans-Bold.ttf` have no U+2212 (`SIGN_MISSING` in `tallyhour-core`), so krilla draws a missing-glyph box. This is already on `main`.

**Files:**
- Modify: the PDF text path in `crates/tallyhour-export/src/pdf/` (one place every placed text goes through, e.g. `PageFlow::text`, or a new `PdfText` class in its own file), `src/constants/pdf.rs`
- Test: `crates/tallyhour-export/tests/pdf_layout.rs`

**Interfaces:**
- Produces: PDF text replaces each character the PDF fonts do not cover with a printable stand-in from one constant table: `PDF_GLYPH_STAND_INS: [(char, char); N]` holding at least `('\u{2212}', '-')`. JSON, CSV, Excel and the app UI keep U+2212.

- [ ] **Step 1: Tests**: `a_missing_month_prints_a_minus_the_font_has`: a missing-hours Salary PDF places the difference text as `-…` (ASCII hyphen-minus), and every placed character on every page is covered by `PdfFonts` (add a coverage query to `PdfFonts` if needed). Update the existing missing-ink test if it matches on U+2212.
- [ ] **Step 2: Run; expect failure.**
- [ ] **Step 3: Implement** the substitution where text is placed, before width measuring and fitting, so right alignment uses the stand-in's width.
- [ ] **Step 4: Run `pdf_layout`, `pdf_writer`, `document` alone; clippy; fmt.**
- [ ] **Step 5: Commit** `fix(export): print missing hours with a minus the PDF font has`
