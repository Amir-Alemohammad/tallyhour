# Salary Statement Style Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the PDF salary statement and its preview easy to read (mockup A, "Calm and airy"): Hours, Pay, a large Salary due, then the rest, in a calmer print style.

**Architecture:** The shared export model (`crates/tallyhour-export/src/document/`) splits the statement into a Hours section and a Pay section that ends in a new `RowStyle::Due` row. The PDF layout (`src/pdf/`) gets new spacing, inks and a Due row treatment; a `CellTone` marks extra and missing hours. The Tauri preview mapper and `PagePreview.svelte` carry the same row style and tones so the dialog matches the PDF.

**Tech Stack:** Rust (krilla PDF, rust_xlsxwriter, csv), ts-rs, Svelte 5 + TypeScript, vitest.

**Spec:** `docs/superpowers/specs/2026-12-20-tallyhour-statement-style-design.md`

## Global Constraints

- No change to any figure, label wording, rounding or pay rule. Row labels stay exactly as today.
- No filled shapes, logo or colour bands; the page keeps fixed paper colours. App themes untouched.
- Section print titles: `Hours`, `Pay`, `Pay settings used` (stored in this case; uppercased only when printed).
- Title 18 pt bold. Section titles 8 pt bold uppercase muted. Rows 18 pt tall. Row rule colour `#EEF0F2`, none under a table's last row.
- Salary due: 1.5 pt dark rule above, bold body-size label, amount 13 pt bold right-aligned.
- Extra hours ink `#9A5A00`, missing hours ink `#C2373A`; all else body text colour.
- Column headers use the section-title style (8 pt bold uppercase muted).
- Excel summary sheet: bold caption row before each group. CSV: same rows, same order, no caption rows. JSON unchanged.
- A one-month statement with every option on fits on one A4 page.
- Clean code (hard rule): constants in `constants/`, types in `types/`, one responsibility per file, helpers as classes or private methods, no free helper functions in tests.
- Tests run one file at a time (`cargo test -p <crate> --test <file> -- --test-threads=1`; `pnpm exec vitest run --config ui/vite.config.ts <file>`), judged by exit code. Never the whole suite.
- Check `free -m` before a build; `CARGO_BUILD_JOBS=2`.

## Review Focus

1. Missing hours (negative difference): red ink in PDF and preview; a zero difference stays plain. Test in Task 2 (`a_missing_month_prints_the_difference_in_red`) and Task 3.
2. Hourly pay mode (no "Deduct missing hours" row, different regular-pay label): still Hours then Pay, Due last. Test in Task 1 (`hourly_pay_splits_the_same_way`).
3. Summary/Detailed/Weekly reports with Salary off: no Hours/Pay sections and no caption rows in Excel. Test in Task 1 (`no_captions_without_the_statement`).
4. The Due row near the page bottom: its rule and amount stay together on one page. Test in Task 2 (`the_due_row_never_splits_from_its_rule`).
5. A Detailed PDF breaking across pages: rules still sit under every row except the last of the table, header repeats. Task 2 updates `every_printed_row_has_one_rule_under_it_plus_the_header_rule`.

---

### Task 1: Hours and Pay sections, Due row, Excel captions

**Files:**
- Create: `crates/tallyhour-export/src/document/hours_section.rs`, `crates/tallyhour-export/src/document/pay_section.rs`
- Delete: `crates/tallyhour-export/src/document/statement_section.rs`
- Modify: `src/types/section_kind.rs`, `src/types/row_style.rs`, `src/document/item_table.rs`, `src/document/mod.rs`, `src/document/document_builder.rs`, `src/document/summary_table.rs`, `src/document/sheet_list.rs`, `src/constants/document.rs`
- Test: `crates/tallyhour-export/tests/document.rs`, `tests/xlsx_writer.rs`, `tests/csv_writer.rs`

**Interfaces:**
- Produces: `SectionKind::{Hours, Pay, Settings, Groups, Weekly, Entries}` (`Statement` removed); `RowStyle::{Normal, Strong, Total, Due}`; `ItemTable::due(label: &str, value: Cell) -> Row`; `HoursSection::build(&StatementInput) -> Section` (print_title `Some("Hours")`); `PaySection::build(&StatementInput) -> Section` (print_title `Some("Pay")`, last row style `Due`); `SummaryTable::of(&ExportDocument) -> Table` (flat, CSV) and `SummaryTable::with_captions(&ExportDocument) -> Table` (XLSX); constants `HOURS_PRINT_TITLE = "Hours"`, `PAY_PRINT_TITLE = "Pay"`.

- [ ] **Step 1: Update and add tests in `tests/document.rs`**
  - Replace every `SectionKind::Statement` lookup: hours rows via `SectionKind::Hours`, pay rows via `SectionKind::Pay` (the old index `rows[4]` for regular pay becomes `Pay` `rows[1]`).
  - `statement_splits_into_hours_then_pay`: section kinds in order start `[Hours, Pay, Settings, …]`; Hours labels `["Required hours", "Worked hours", "Extra hours"]`; Pay labels `["Effective hourly rate", <regular label>, <overtime label>, "Salary due"]`; Pay's last row style `RowStyle::Due`, all other rows `Normal`; print titles `Some("Hours")`, `Some("Pay")`.
  - `hourly_pay_splits_the_same_way`: with `PayMode::Hourly`, same kinds and Due last.
  - Update the section-order test at line ~317 to the new kinds.
- [ ] **Step 2: Tests in `tests/xlsx_writer.rs` and `tests/csv_writer.rs`**
  - xlsx `summary_sheet_has_bold_captions`: Summary sheet rows contain `Hours`, `Pay`, `Pay settings used` caption rows (empty value cell), each directly before its group's first row.
  - xlsx `no_captions_without_the_statement`: a Summary report with Salary off has no caption rows.
  - csv `salary_csv_rows_are_unchanged`: Salary CSV item column equals info rows, then Required, Worked, Extra, Rate, regular, overtime, Salary due, then settings rows; no caption rows.
- [ ] **Step 3: Run them; expect compile failure** (`SectionKind::Hours` missing).
  Run: `cargo test -p tallyhour-export --test document -- --test-threads=1`
- [ ] **Step 4: Implement.** Hours/Pay sections take the rows from today's `StatementSection` unchanged, split 3/4. Caption row = `ItemTable::strong(title, Cell::Text(String::new()))`. `SheetList` uses `with_captions` and treats `Hours | Pay | Settings` as summary sections. Update the `RowStyle` doc comment (`Total` rows skipped in CSV; `Due` kept). Fix every other compile error in the crate and in `src-tauri` caused by the removed variant.
- [ ] **Step 5: Run each touched test file alone, then `cargo test -p tallyhour-export --test csv_writer`, `--test xlsx_writer`, `--test json_writer`, `--test text_preview`, `--test section_plan`, and `cargo test -p tallyhour --test export_service`, one at a time. All exit 0.** Update `text_preview`/`export_service` expectations only where the caption rows legitimately appear.
- [ ] **Step 6: Commit** `feat(export): split the statement into Hours and Pay with a Salary due row`

### Task 2: Calm PDF style

**Files:**
- Create: `crates/tallyhour-export/src/types/cell_tone.rs`
- Modify: `src/constants/pdf.rs`, `src/types/pdf_page.rs`, `src/types/mod.rs`, `src/pdf/table_layout.rs`, `src/pdf/page_layout.rs`, `src/pdf/renderer.rs`
- Test: `crates/tallyhour-export/tests/pdf_layout.rs`

**Interfaces:**
- Consumes: `RowStyle::Due`, section print titles (Task 1).
- Produces: `CellTone::{Plain, Extra, Missing}` with `CellTone::of(cell: &Cell) -> CellTone` (`SignedMinutes(m)`: `m > 0` Extra, `m < 0` Missing, else Plain; every other cell Plain), deriving `Serialize, Deserialize` with `rename_all = "lowercase"` and `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]`; `Ink::{Text, Muted, Faint, Rule, Strong, Extra, Missing}`; `PlacedRule { x1, x2, y, ink, width: f32 }`.
- Constants (values pinned): `TITLE_SIZE = 18.0`, `ROW_HEIGHT = 18.0`, `ROW_BASELINE = 12.5`, `SECTION_GAP = 18.0`, `SECTION_TITLE_HEIGHT = 16.0`, `HEADER_GAP = 22.0` (space under the page header, replaces `SECTION_GAP` there), `DUE_SIZE = 13.0`, `DUE_ROW_HEIGHT = 28.0`, `DUE_BASELINE = 19.0`, `DUE_RULE_WIDTH = 1.5`, `SIGNATURE_TOP_GAP = 10.0`, `INK_RULE = [0xEE,0xF0,0xF2]`, `INK_STRONG = [0x1B,0x1F,0x22]`, `INK_EXTRA = [0x9A,0x5A,0x00]`, `INK_MISSING = [0xC2,0x37,0x3A]`. Keep `RULE_WIDTH = 0.75` for ordinary rules.

- [ ] **Step 1: Tests in `tests/pdf_layout.rs`**
  - Update `one_page_statement_in_spec_order` to the order: title, `HOURS`, `Required hours`, `PAY`, `Salary due`, `PAY SETTINGS USED`, `Project`-header (`PROJECT`), `Employee signature`; still one page with every option on.
  - Update `every_printed_row_has_one_rule_under_it_plus_the_header_rule`: one rule under each row except each table's last row, plus each header rule.
  - `the_due_row_prints_large_with_a_thick_rule_above`: the `Salary due` amount text has size 13.0, bold; a rule with `width == 1.5` and `ink == Ink::Strong` lies above its baseline and below the previous row.
  - `an_extra_month_prints_the_difference_in_amber` / `a_missing_month_prints_the_difference_in_red`: the difference cell's ink is `Ink::Extra` / `Ink::Missing`; with zero difference `Ink::Text`.
  - `section_titles_and_headers_are_small_uppercase`: `HOURS`, `PAY`, `PAY SETTINGS USED` and column headers are 8.0 pt, bold, `Ink::Muted`.
  - `the_due_row_never_splits_from_its_rule`: push the statement near the page bottom (e.g. many filter lines or a test input that starts the Pay section low); the thick rule and the due amount are on the same page.
- [ ] **Step 2: Run; expect failures.** `cargo test -p tallyhour-export --test pdf_layout -- --test-threads=1`
- [ ] **Step 3: Implement.** Section titles printed with `to_uppercase()`; column headers small uppercase muted; the Due row: `ensure(DUE_ROW_HEIGHT)`, thick rule at its top, label bold body size, amount `DUE_SIZE` bold; cell ink from `CellTone` via a private `TableLayout` method; renderer strokes `rule.width`; signature gets `SIGNATURE_TOP_GAP` above it.
- [ ] **Step 4: Run `pdf_layout`, then `pdf_writer` alone; exit 0.**
- [ ] **Step 5: Commit** `feat(export): calmer PDF style with a large Salary due`

### Task 3: Preview matches the PDF

**Files:**
- Modify: `src-tauri/src/types/export_preview.rs`, `src-tauri/src/views/export_preview_mapper.rs`, `ui/src/screens/reports/PagePreview.svelte`, `ui/src/test/ExportFixture.ts`, `ui/src/constants/mock.ts`, `ui/src/dev/MockExport.ts`, generated `ui/src/types/generated/*`
- Test: `ui/src/screens/reports/__tests__/PagePreview.test.ts`, `src-tauri/tests/export_service.rs`

**Interfaces:**
- Consumes: `RowStyle::Due`, `CellTone` (Task 2).
- Produces: `PreviewRow { cells: Vec<String>, strong: bool, due: bool, tones: Vec<CellTone> }` (`strong` = style is `Strong` or `Total`; `due` = style is `Due`; `tones` one per cell).

- [ ] **Step 1: Tests.**
  - `export_service.rs` `preview_rows_carry_due_and_tones`: Salary preview's Pay table last row has `due: true, strong: false`; Hours difference row `tones == [Plain, Extra]` for an extra month.
  - `PagePreview.test.ts`: a `due` row renders its `tr` with class `due`; a cell with tone `extra` has class `extra`, `missing` has class `missing`; captions keep their text (`Hours`) with uppercase applied by CSS (class `caption`). Update existing fixtures to include `due` and `tones`.
- [ ] **Step 2: Run; expect failures** (`cargo test -p tallyhour --test export_service -- --test-threads=1`; `pnpm exec vitest run --config ui/vite.config.ts ui/src/screens/reports/__tests__/PagePreview.test.ts`).
- [ ] **Step 3: Implement.** Mapper fills `due` and `tones`; `pnpm types` regenerates TS. `PagePreview.svelte` mirrors the PDF style: title 18px; `.caption` 8px bold uppercase `#4d565c` with letter-spacing .06em; rows padding so a row is ~18px; row rule `#eef0f2`, none on a table's last row; `th` in caption style; `tr.due td` with `border-top: 1.5px solid #1b1f22`, amount 13px bold; `.extra` `#9a5a00`, `.missing` `#c2373a`; more gap before the signature.
- [ ] **Step 4: Run both test files alone, `pnpm types:check`, `pnpm lint`; exit 0.** Then run every other `ui/src/screens/reports/__tests__/*.test.ts` file one at a time.
- [ ] **Step 5: Commit** `feat(ui): export preview matches the calmer statement`

### Task 4: Docs

**Files:** `CHANGELOG.md`, `README.md` (only if it describes the statement layout).

- [ ] **Step 1:** CHANGELOG 0.1.0 line: "Calmer salary statement: Hours, Pay and a large Salary due; softer dark theme."
- [ ] **Step 2:** `pnpm exec prettier --check CHANGELOG.md README.md`; commit `docs: note the calmer statement`.
