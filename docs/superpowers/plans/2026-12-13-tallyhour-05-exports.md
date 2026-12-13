# Tallyhour Plan 5: Exports — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship the Export dialog and its four writers. From Reports, the owner picks PDF, Excel, CSV or JSON and one of Salary statement, Summary, Detailed or Weekly, sees a live preview, and saves the file through the system save dialog. The file is built from the same report as the Reports screen (same period, filters and group-by).

**Architecture:**
- A new crate, `crates/tallyhour-export`, takes a core `Report` plus a `StatementInput` (settings, report kind, options, applied filters, required-hours note) and returns bytes. It never touches the database.
  - It first builds one format-neutral `ExportDocument`: header fields plus typed `Section`s, each holding a `Table` of typed `Cell`s.
  - Each writer reads the document: CSV (`csv`), XLSX (`rust_xlsxwriter`, numeric cells), PDF (`krilla`, with an embedded Noto Sans font and our own small table layout).
  - JSON is the exception: it serializes a typed `schema: 1` model built from the same input and the same section choice.
- `src-tauri` adds:
  - an `ExportService`, which loads `ReportSource`, builds the report exactly as `ReportService` does, and returns either a preview or the file bytes;
  - two commands: `export_preview` returns the PDF page model, or the text of the CSV, JSON or XLSX outline; `export_file` opens the save dialog in Rust through `tauri-plugin-dialog` and writes the file.
- The UI adds:
  - an `ExportStore` (latest-wins previews);
  - an `ExportDialog` built as in the mockup, with a `PagePreview` drawn from Rust's page model;
  - the Reports Export button opens the dialog, and "Change" opens the Reports range picker and returns to the dialog afterwards.

**Tech Stack:** as plans 2–4 (Rust 1.98.1, Tauri 2.13.1, ts-rs 12, Svelte 5.61 runes, Vite 8, Vitest 5). New exact pins:
- `krilla = "=0.8.2"` (`default-features = false`, `features = ["simple-text"]`);
- `skrifa = "=0.42.1"` (the version krilla already pulls in, so it adds no compile);
- `rust_xlsxwriter = "=0.106.0"`, `csv = "=1.4.0"`, `tauri-plugin-dialog = "=2.9.0"`;
- dev only: `zip = { version = "=9.9.0", default-features = false, features = ["deflate"] }`, the same crate `rust_xlsxwriter` already compiles.

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 5, 6.3, 7.3 (statement working, settings and filters), 7.4, 9, 11 and 16 apply. Visual source of truth: `docs/mockup/app.dc.html` (`EXPORT DIALOG` block, lines 379–440; logic in `exportData()`, `exportFile()` and `exportVals()`; CSS `.pt`, `.seg`, `.overlay`).

**Plan series:** plan 5 of 9. It builds on plan 4 as merged, including plan-4 Tasks 13–14:
- `ReportsScreen` (`onexport` prop), `App` (`MESSAGES.exportSoon`);
- `MockReport.view(query)`, `MockPeriods`.

Calendar is plan 6.

**Why `krilla` (spec 16 leaves the PDF library to the builder):**
- **`krilla` 0.8.2:** pure Rust; embeds and subsets TrueType fonts (Unicode text, so `−`, `×`, `€` and `–` work); maintained by the typst authors; no layout engine. We draw text and rules at positions we compute, which is all a statement page needs.
- **`genpdf`:** gives tables, but is unmaintained since 2021 and sits on `printpdf` 0.3 and `rusttype`.
- **`printpdf` 0.13:** its layout runs through an HTML/azul stack, which is heavy for a memory-limited machine.
- **`pdf-writer`:** we would have to write the CID font embedding by hand.
- **Typst as a library:** far too heavy.

**Font:** Noto Sans Regular and Bold (SIL OFL 1.1, © Google LLC), copied from the machine's `fonts-noto-core` package into the crate and committed.
- The UI's `@fontsource` packages ship only WOFF/WOFF2, which krilla cannot read, so they are not an option.
- The license and attribution go in `crates/tallyhour-export/assets/fonts/OFL.txt`, plus one line in `README.md`.

## Global Constraints

- **All plan 1–4 Global Constraints still apply:**
  - toolchain 1.98.1; exact pins; no floating point for money or durations in Rust (the only floats are XLSX cell values and PDF coordinates);
  - Svelte 5 runes; callback props `on<event>`; stores expose `Readable`s; snake_case command arguments;
  - ts-rs export with `TS_RS_LARGE_INT = "number"`; generated files committed, never hand-edited;
  - Rust is the authority for every displayed figure. The UI computes no number, no file name and no copy that Rust also produces. Only the dev mock duplicates rules (ruling F12, with the class comment).
- **Memory-limited machine** (hard rule):
  - Rust: one test file per command, `cargo test -p <crate> --test <file> -- --test-threads=1`. `.cargo/config.toml` keeps `jobs = 2`.
  - UI, from the repo root: `npx vitest run --config ui/vite.config.ts <one-test-file> --no-file-parallelism`.
  - Never run a whole suite. Run `free -m` before the first compile that pulls in the new crates; stop under 3 GB available.
- **Clean code** (hard rule):
  - one responsibility per file;
  - Rust types in `types/`, constants in `constants/`, logic in `impl` blocks (no free functions; test helpers in `tests/support/mod.rs`);
  - TypeScript types in `types/`, constants in `constants/`, helpers as class methods;
  - no duplicated logic.
- **Export = Reports:** an export uses the Reports period, filter and group-by, and is built by `ReportSource::build`. Its worked hours, required hours, salary and group hours equal the Reports view for the same query (test in Task 10).
- **Statement (spec 7.3):** the salary block always shows the working (required, worked, difference, effective hourly rate, regular pay, overtime hours × multiplier, total) and the pay settings used. When filters are active, every format names them.
- **Sections per report kind** (`SectionPlan`). The option checkboxes are honored, and each kind forces (*locks*) its own section on:

  | Kind | Locked section | Other sections |
  |---|---|---|
  | `salary` | statement (+ settings) | groups and entries by option |
  | `summary` | groups table | statement and entries by option |
  | `detailed` | entries table | statement and groups by option |
  | `weekly` | none; the weekly table is always present | statement, groups and entries by option |

  The signature option affects only the PDF and its preview.
- **Section order** (spec 9; it overrides the mockup preview's order), in PDF, preview, XLSX sheets and JSON keys: header, statement, settings, groups, weekly, entries, signature, footer.
- **File name** (spec 9): `tallyhour-<report>-<YYYY-MM-DD>_<YYYY-MM-DD>.<ext>`.
  - `<report>` is one of `salary-statement`, `summary`, `detailed`, `weekly`.
  - `<ext>` is one of `pdf`, `xlsx`, `csv`, `json`.
  - Built only by `ExportFileName::of`.
- **Formats:**
  - **PDF:** A4 (595.28 × 841.89 pt), 48 pt margins, Noto Sans embedded and subset, no browser.
  - **XLSX:** one sheet per section:
    - sheet names `Summary` (info + statement + settings), `Projects`/`Tags`/`Days`/`Descriptions` (groups), `Weekly`, `Entries`;
    - durations are numbers of days with format `[h]:mm`; decimal hours are numbers with `0.00`; shares are fractions with `0.0%`;
    - money is numbers with `"$"#,##0.00`, `"€"#,##0.00` or `#,##0 "IRT"`; dates use `yyyy-mm-dd` and times `hh:mm`.
  - **CSV:** UTF-8, comma-separated, `\n` line ends. It holds only the report kind's primary table (statement for `salary`, groups for `summary`, entries for `detailed`, weekly matrix for `weekly`). It has no total rows. Money is plain (`2703.10`), dates ISO.
  - **JSON:** `serde_json` pretty (two-space indent), first key `"schema": 1`.
- **Copy** (exact; mockup unless marked *plan*):
  - Dialog: aria and title `Export report`; `Close` (icon) and `Close` (button); labels `Format`, `Report`, `Period`, `Change`.
    - Format segments `PDF`, `Excel`, `CSV`, `JSON`; report segments `Salary statement`, `Summary`, `Detailed`, `Weekly`. *Plan:* the Segmented arias are `Format` and `Report`.
    - Options `Salary summary (required, worked, extra hours)`, `Hours by {project|tag|day|description}` (*plan*: the noun follows the group-by), `Every time entry`, `Signature lines (PDF)`.
    - Line `Uses the filters set in Reports. File: {file name}` (name in `.mono`).
    - Primary button `Download {PDF|Excel|CSV|JSON}`; toast `Saved {file name}`.
  - Document titles (*plan*): `Salary statement` (the mockup's `Monthly time report` is wrong for periods that are not a month), `Summary report`, `Detailed report`, `Weekly report`.
  - Header: employee name on the right, `To: {manager}` below it (each line left out when the name is empty); `Filters: {text}` under the period when filters are active.
  - Filter text (*plan*): parts `Project: {name}`, `Tag: {name}`, `Billable only`, `Non-billable only`, joined with ` · `.
  - Statement rows: `Required hours`, `Worked hours`, `Extra hours` / `Missing hours` (value `+5:45` / `−0:45`, U+2212), `Effective hourly rate`, `PayLabels::regular(..)`, `Overtime pay ({H:MM} × {factor})`, `Salary due` (strong).
  - Settings rows (*plan*), print title `Pay settings used`:
    - `Pay`: `Monthly salary, $2,600.00` or `Hourly rate, $20.00`;
    - `Required hours basis`: the Reports required note, e.g. `145h · default`;
    - `Overtime multiplier`: `PayLabels::overtime_factor` (`1×`, `unpaid`);
    - `Deduct missing hours`: `Yes` / `No` (monthly pay only);
    - `Rounding`: `Off` / `5 min` / `15 min` / `30 min`.
  - Info rows (CSV statement and the XLSX Summary sheet): `Employee`, `Manager`, `Period`, `Filters` (only when active), `Currency` (`USD`).
  - Columns:
    - statement and settings: `Item`, `Value`;
    - groups: `{Project|Tag|Day|Description}`, `Entries`, `Hours`, `Decimal hours`, `Share`;
    - weekly matrix: `{Group}`, one column per week label, `Total`; weekly print: `Week`, `Hours`;
    - entries: `Date`, `Start`, `End`, `Duration`, `Decimal hours`, `Project`, `Description`, `Tags`, `Billable` (`Yes`/`No`).
  - Totals row label `Total`; signature labels `Employee signature`, `Manager approval`.
  - Footer: `Made with Tallyhour · rate {rate}/h · exact times` or `… · rounded to {n} min`, and *plan* `Page {n} of {m}`.
  - Preview: entries capped at 14 rows, then `… and {n} more entries`; text previews capped at 60 lines, then `…`.
  - Empty texts print as `—` (PDF and preview only).
- **Print columns** (mockup widths): groups name 56 %, `Hours` 22 %, `Share` 22 %; entries `Date` 18 %, `Description` 44 %, `Project` 24 %, `Duration` 14 %; weekly print `Week` 60 %, `Hours` 40 %; statement and settings `Item` 70 %, `Value` 30 %. Numbers are right-aligned.

## Review Focus

1. **An empty period** (no entries, or filters that match nothing): every format is still valid.
   - PDF: one page, the working at `0:00`, and the signature.
   - CSV: the header row only. JSON: `"entries": []`. XLSX: the sheets with headers.
   - Tests: Tasks 3, 5, 6, 9.
2. **Long months in the PDF** (120 entries, 300-character descriptions):
   - pages break with the table header repeated and `Page n of m`;
   - long cells are cut with `…` inside their column;
   - the signature block is never split from itself.
   - Tests: Task 8.
3. **Text that breaks CSV or Excel** (commas, quotes, newlines, a leading `=`, `+`, `-` or `@` in a description or project name):
   - CSV quotes correctly, and text cells starting with those four characters get a leading `'` so Excel does not run them as formulas;
   - XLSX writes them as strings.
   - Tests: Tasks 5 and 7.
4. **Characters the bundled font lacks** (Persian text, emoji in a description): layout and writing never panic, and the PDF is still produced. Tests: Tasks 8 and 9.
5. **The save dialog is cancelled, or the write fails** (missing or read-only folder):
   - nothing is written, no `Saved` toast, and the dialog stays open;
   - a failure shows the error toast.
   - Tests: Task 10 (`write_to` → `AppError::Io`) and Task 12 (store).

---

## File structure

```
Cargo.toml                                   workspace deps: krilla, skrifa, rust_xlsxwriter, csv, zip, tauri-plugin-dialog
package.json                                 "types" also exports tallyhour-export
README.md                                    one font attribution line
crates/tallyhour-core/
  src/number_text.rs   src/pay_difference.rs  src/types/pay.rs (+ PayDifference)  src/constants/mod.rs (+ labels)
  tests/number_text.rs
crates/tallyhour-export/
  Cargo.toml  assets/fonts/{NotoSans-Regular.ttf,NotoSans-Bold.ttf,OFL.txt}
  src/lib.rs  src/constants/mod.rs
  src/types/{mod,export_format,report_kind,export_options,applied_filters,statement_input,document,section_set,group_name,json_export,pdf_page,export_error}.rs
  src/file_name.rs  src/section_plan.rs  src/group_names.rs  src/filter_text.rs  src/cell_text.rs
  src/document/{mod,info_rows,statement_section,settings_section,group_section,weekly_section,entry_section}.rs
  src/writers/{mod,csv_writer,json_writer,xlsx_writer,xlsx_formats,text_preview}.rs
  src/pdf/{mod,fonts,text_fit,page_flow,table_layout,page_layout,renderer}.rs
  tests/support/mod.rs  tests/{file_name,section_plan,document,csv_writer,json_writer,xlsx_writer,pdf_layout,pdf_writer,text_preview,samples}.rs
src-tauri/
  Cargo.toml (+ tallyhour-export, tauri-plugin-dialog)
  src/types/{export_request,export_preview,export_saved}.rs
  src/views/{applied_filters_mapper,export_preview_mapper}.rs   src/views/{display_text,kpi_mapper,chart_mapper,group_mapper,detail_mapper,salary_preview_mapper}.rs (onto NumberText)
  src/services/{export_service,save_picker}.rs   src/errors/app_error.rs (From<ExportError>)
  src/commands/exports.rs  src/app/{command_registry,app_builder}.rs  src/constants/mod.rs
  tests/export_service.rs  tests/ipc.rs  tests/support/mod.rs
ui/src/
  types/generated/*.ts   types/api.ts (+ ExportApi)  types/reports.ts (+ ReportScope)  types/export.ts
  constants/commands.ts  constants/export.ts  constants/messages.ts (− exportSoon, + exportSaved)
  services/ExportService.ts
  stores/ExportStore.ts  stores/ReportsStore.ts (+ scope)  stores/__tests__/support/FakeExportApi.ts
  components/Dialog.svelte (+ flush)  components/DialogHead.svelte  components/Checkbox.svelte (+ disabled)  components/RangePicker.svelte (bindable open)
  screens/reports/{ExportDialog,ExportPreviewPane,PagePreview}.svelte  screens/reports/{ReportsScreen,ReportsHeader}.svelte  App.svelte
  dev/MockExport.ts  dev/MockBackend.ts
  test/ExportFixture.ts
.superpowers/sdd/2026-12-13-tallyhour-05-exports/*.png   screenshots and sample files (Task 15)
```

---

### Task 1: Core number text and the pay difference, shared with the app

The export crate cannot depend on `src-tauri`, so it cannot reach the rules that turn numbers into text in `src-tauri`'s `DisplayText`. This task moves them into core, so both crates use one copy.

**Files:**
- Create: `crates/tallyhour-core/src/number_text.rs`, `crates/tallyhour-core/src/pay_difference.rs`, `crates/tallyhour-core/tests/number_text.rs`
- Modify: `crates/tallyhour-core/src/{lib.rs,types/pay.rs,constants/mod.rs}`; `src-tauri/src/views/{display_text,kpi_mapper,chart_mapper,group_mapper,detail_mapper,salary_preview_mapper}.rs`; `src-tauri/src/constants/mod.rs`; `src-tauri/tests/report_kpis.rs`
- Test: `crates/tallyhour-core/tests/number_text.rs`. Reruns: `src-tauri/tests/{report_kpis,report_sections,report_service,salary_preview}.rs`

**Interfaces:**
- Produces:
  - **`NumberText`** (`core/src/number_text.rs`), the one place report numbers become text:
    - `whole_minutes(minutes: Decimal) -> i64` (half away from zero);
    - `hm_rounded(minutes: Decimal) -> String`;
    - `percent(part: Decimal, whole: Decimal) -> String` (one decimal, no `%`, `"0.0"` when `whole` is 0);
    - `decimal_hours(minutes: i64) -> String` (minutes ÷ 60, two decimals, half away from zero: `4930` → `"82.17"`).
    - The bodies move unchanged from `src-tauri/src/views/display_text.rs`.
  - `src-tauri`'s `DisplayText` keeps only `entries(count)`. Every caller of the moved methods switches to `NumberText` (no pass-throughs).
  - **`PayDifference { extra: bool, minutes: i64 }`** (in `types/pay.rs`). `minutes` is the absolute rounded value; `extra` is true when the rounded difference is ≥ 0 (ruling R2 of plan 4). The impl (`pay_difference.rs`):
    - `of_minutes(difference: Decimal) -> PayDifference`;
    - `of(pay: &PayBreakdown) -> PayDifference`;
    - `label(&self) -> &'static str` (`Extra hours` / `Missing hours`);
    - `sign(&self) -> &'static str` (`+` / `−`);
    - `signed_hm(&self) -> String` (`+5:45`).
  - These constants move from `src-tauri/src/constants` to core and are imported from there: `LABEL_EXTRA_HOURS`, `LABEL_MISSING_HOURS`, `SIGN_EXTRA`, `SIGN_MISSING`, `WHOLE_PERCENT`. `KpiMapper` takes `extra`, the label and the sign from `PayDifference`.

- [ ] **Step 1: Write the failing tests.**

```rust
// crates/tallyhour-core/tests/number_text.rs
#[test]
fn number_text_rules() {
    assert_eq!(NumberText::percent(dec!(4115), dec!(9045)), "45.5");
    assert_eq!(NumberText::percent(dec!(1), dec!(0)), "0.0");
    assert_eq!(NumberText::hm_rounded(dec!(414.2857)), "6:54");
    assert_eq!(NumberText::whole_minutes(dec!(-0.5)), -1);
    assert_eq!((NumberText::decimal_hours(4930), NumberText::decimal_hours(9045), NumberText::decimal_hours(0)), ("82.17".into(), "150.75".into(), "0.00".into()));
}
#[test]
fn pay_difference_follows_rounded_minutes() {
    let extra = PayDifference::of_minutes(dec!(345));
    assert_eq!((extra.extra, extra.minutes, extra.label(), extra.signed_hm()), (true, 345, "Extra hours", "+5:45".to_string()));
    let tiny = PayDifference::of_minutes(dec!(-0.4));
    assert_eq!((tiny.extra, tiny.signed_hm()), (true, "+0:00".to_string()));
    let missing = PayDifference::of_minutes(dec!(-45));
    assert_eq!((missing.extra, missing.minutes, missing.label(), missing.signed_hm()), (false, 45, "Missing hours", "−0:45".to_string()));
}
```

  In `src-tauri/tests/report_kpis.rs::display_text_rules`, the `percent` and `hm_rounded` assertions switch to `NumberText`; `DisplayText::entries` stays.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-core --test number_text -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** `NumberText` and `PayDifference`, move the constants, and switch the six `src-tauri` view files.
- [ ] **Step 4: Run, one at a time:** `--test number_text` (core), then `cargo test -p tallyhour --test report_kpis -- --test-threads=1`, `--test report_sections`, `--test report_service`, `--test salary_preview`. Expected: PASS, with no assertion values changed.
- [ ] **Step 5: Commit.** `git commit -m "refactor(core): number text and pay difference shared by the app and exports"`

---

### Task 2: Export crate skeleton, option types, section plan and file name

**Files:**
- Create: `crates/tallyhour-export/Cargo.toml`, `src/lib.rs`, `src/constants/mod.rs`, `src/types/{mod,export_format,report_kind,export_options,applied_filters,statement_input,section_set,group_name,export_error}.rs`, `src/{file_name,section_plan,group_names,filter_text}.rs`, `tests/support/mod.rs`, `tests/{file_name,section_plan}.rs`
- Modify: `Cargo.toml` (workspace deps: the six new pins in Tech Stack), `package.json` (`types` script)
- Test: `crates/tallyhour-export/tests/{file_name,section_plan}.rs`

**Interfaces:**
- **Crate setup:**
  - Dependencies: `tallyhour-core`, `chrono`, `rust_decimal`, `serde`, `serde_json`, `thiserror`, `csv`, `rust_xlsxwriter`, `krilla`, `skrifa` (all `workspace = true`); `ts-rs` optional.
  - Feature `ts = ["dep:ts-rs", "tallyhour-core/ts"]`. Dev dependencies: `rust_decimal_macros`, `zip`.
  - The `types` script appends `&& cargo test -p tallyhour-export --features ts --lib export_bindings -- --test-threads=1`.
- **Types:**
  - **`ExportFormat`** `Pdf | Xlsx | Csv | Json`, serde `lowercase`, TS derive `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]` (as core's `Currency`).
    - `extension(&self) -> &'static str` (`pdf`, `xlsx`, `csv`, `json`);
    - `label(&self) -> &'static str` (`PDF`, `Excel`, `CSV`, `JSON`; the save-dialog filter name).
  - **`ReportKind`** `Salary | Summary | Detailed | Weekly`, serde `lowercase`, TS.
    - `slug(&self)` → `salary-statement`, `summary`, `detailed`, `weekly`;
    - `title(&self)` → the document titles in Global Constraints.
  - **`ExportOptions { salary: bool, groups: bool, entries: bool, signature: bool }`** (TS).
  - **`ExportOptionKey`** `Salary | Groups | Entries | Signature` (TS, `lowercase`).
  - **`SectionSet { statement: bool, groups: bool, weekly: bool, entries: bool, signature: bool }`**. Settings go with `statement`.
  - **`AppliedFilters { project: Option<String>, tag: Option<String>, billable: BillableFilter }`** (names already resolved).
  - **`StatementInput<'a> { report: &'a Report, settings: &'a Settings, kind: ReportKind, options: ExportOptions, filters: AppliedFilters, required_note: String }`**. Employee and manager come from `settings.your_name` / `manager_name`.
  - **`GroupName { column: &'static str, noun: &'static str, sheet: &'static str }`**.
  - **`ExportError`** (thiserror): `Csv(String)`, `Json(String)`, `Xlsx(String)`, `Pdf(String)`.
- **Logic:**
  - **`SectionPlan::sections(kind: ReportKind, options: &ExportOptions) -> SectionSet`** and **`SectionPlan::locked(kind: ReportKind) -> Option<ExportOptionKey>`**, per the Global Constraints table.
  - **`ExportFileName::of(kind: ReportKind, period: &Period, format: ExportFormat) -> String`**.
  - **`GroupNames::of(by: GroupBy) -> GroupName`**:
    - `Project` → (`Project`, `project`, `Projects`);
    - `Tag` → (`Tag`, `tag`, `Tags`);
    - `Day` → (`Day`, `day`, `Days`);
    - `Description` → (`Description`, `description`, `Descriptions`).
  - **`FilterText::describe(filters: &AppliedFilters) -> Option<String>`**: `None` when nothing is filtered.
- **Test support:** `tests/support/mod.rs` provides `Fixture`. `Fixture::spec()` builds a November 2026 report with `ReportBuilder::build` in zone `FixedOffsetZone::new(0)`:
  - Settings: monthly 2600 USD, 145 h, 1×, deduct on, `your_name "Alex Doe"`, `manager_name "Sam Lee"`. Projects: 1 `Platform API`. Tags: 1 `backend`.
  - Entry 1: project 1, tag 1, `Rate limiter, "v2"`, `utc(2026,11,2,8,0)`, 4115 min.
  - Entry 2: no project, no tags, empty description, `utc(2026,11,9,8,0)`, 4930 min.
  - Total 9045 min (the spec example).
  - Helpers:
    - `Fixture::empty()` (same settings, no entries);
    - `Fixture::with(settings, entries)` (same projects and tags as `spec`);
    - `fixture.input(kind, options) -> StatementInput<'_>` (no filters; `required_note "145h · default"`);
    - `Fixture::all_options() -> ExportOptions` (all true);
    - `Fixture::defaults() -> ExportOptions` (`salary`, `groups` and `signature` true, `entries` false; the UI default).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/file_name.rs
#[test]
fn file_name_follows_the_spec() {
    let nov = Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(ExportFileName::of(ReportKind::Salary, &nov, ExportFormat::Pdf), "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf");
    assert_eq!(ExportFileName::of(ReportKind::Summary, &nov, ExportFormat::Xlsx), "tallyhour-summary-2026-11-01_2026-11-30.xlsx");
    let week = Period::new(d(2026, 12, 7), d(2026, 12, 13)).unwrap();
    assert_eq!(ExportFileName::of(ReportKind::Weekly, &week, ExportFormat::Csv), "tallyhour-weekly-2026-12-07_2026-12-13.csv");
}
#[test]
fn filter_text_names_each_active_filter() {
    assert_eq!(FilterText::describe(&AppliedFilters { project: None, tag: None, billable: BillableFilter::Any }), None);
    let all = AppliedFilters { project: Some("Platform API".into()), tag: Some("backend".into()), billable: BillableFilter::No };
    assert_eq!(FilterText::describe(&all).unwrap(), "Project: Platform API · Tag: backend · Non-billable only");
}

// tests/section_plan.rs
#[test]
fn each_kind_locks_its_own_section() {
    let none = ExportOptions { salary: false, groups: false, entries: false, signature: false };
    assert_eq!(SectionPlan::sections(ReportKind::Salary, &none), SectionSet { statement: true, groups: false, weekly: false, entries: false, signature: false });
    assert!(SectionPlan::sections(ReportKind::Summary, &none).groups);
    assert!(SectionPlan::sections(ReportKind::Detailed, &none).entries);
    let weekly = SectionPlan::sections(ReportKind::Weekly, &none);
    assert!(weekly.weekly && !weekly.statement && !weekly.groups);
    assert_eq!([ReportKind::Salary, ReportKind::Summary, ReportKind::Detailed, ReportKind::Weekly].map(SectionPlan::locked),
               [Some(ExportOptionKey::Salary), Some(ExportOptionKey::Groups), Some(ExportOptionKey::Entries), None]);
}
#[test]
fn options_add_sections() {
    let all = Fixture::all_options();
    assert_eq!(SectionPlan::sections(ReportKind::Summary, &all), SectionSet { statement: true, groups: true, weekly: false, entries: true, signature: true });
    assert_eq!(GroupNames::of(GroupBy::Tag), GroupName { column: "Tag", noun: "tag", sheet: "Tags" });
}
```

- [ ] **Step 2: Run them, one at a time.** `free -m` first, then `cargo test -p tallyhour-export --test file_name -- --test-threads=1` and `--test section_plan`. Expected: compile errors in the new crate's tests (the first build also fetches and compiles krilla, xlsxwriter and csv).
- [ ] **Step 3: Implement** the manifest, types, constants and the four small classes.
- [ ] **Step 4: Run both again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): export crate with option types, section plan and file name"`

---

### Task 3: The export document (header, statement, settings)

**Files:**
- Create: `crates/tallyhour-export/src/types/document.rs`, `src/document/{mod,info_rows,statement_section,settings_section}.rs`, `src/cell_text.rs`, `tests/document.rs`
- Modify: `src/types/mod.rs`, `src/constants/mod.rs`, `src/lib.rs`
- Test: `crates/tallyhour-export/tests/document.rs`

**Interfaces:**
- Consumes: Task 1 `NumberText`, `PayDifference`; core `PayLabels`, `MoneyFormat`, `DurationFormat`, `DateLabels`; Task 2 `SectionPlan`, `FilterText`, `GroupNames`.
- Produces (`types/document.rs`):

```rust
pub enum Cell { Text(String), Minutes(i64), SignedMinutes(i64), DecimalHours(i64), Share(Decimal),
                Money(Decimal, Currency), Count(u32), Date(NaiveDate), Time(NaiveTime), Bool(bool) }
pub enum Align { Left, Right }
pub struct Column { pub header: String, pub align: Align, pub print_width: Option<u8> } // percent; None = not printed
pub enum RowStyle { Normal, Strong, Total }                                              // Total rows are skipped in CSV
pub struct Row { pub cells: Vec<Cell>, pub style: RowStyle }
pub struct Table { pub columns: Vec<Column>, pub rows: Vec<Row> }
pub enum SectionKind { Statement, Settings, Groups, Weekly, Entries }
pub struct Section { pub kind: SectionKind, pub sheet: String, pub print_title: Option<String>,
                     pub print_header: bool, pub table: Table, pub print_table: Option<Table> }
pub struct ExportDocument { pub kind: ReportKind, pub title: String, pub period: Period, pub period_label: String,
                            pub employee: String, pub manager: String, pub filters: Option<String>, pub currency: Currency,
                            pub info: Vec<Row>, pub sections: Vec<Section>, pub signature: bool, pub footer: String }
```

  - `Section::printed(&self) -> Table`: `print_table` when present, else `table` with only the columns whose `print_width` is set.
  - `ExportDocument::section(&self, kind: SectionKind) -> Option<&Section>`.
  - `ExportDocument::summary_table(&self) -> Table`: `Item`/`Value` columns; info rows, then statement rows, then settings rows. Used by the CSV statement and the XLSX `Summary` sheet.
- **`CellText`**, the one place cells become text:
  - `display(cell: &Cell) -> String` (PDF and previews):
    - empty `Text` → `—`;
    - `Minutes` → `H:MM`; `SignedMinutes` → `+5:45` / `−0:45`; `DecimalHours` → `150.75`;
    - `Share` → `NumberText::percent(share, 1) + "%"`; `Money` → `MoneyFormat::format`; `Count` → digits;
    - `Date` → `DateLabels::day` (`Nov 2`); `Time` → `08:00`; `Bool` → `Yes` / `No`.
  - `plain(cell: &Cell) -> String` (CSV): the same as `display` except
    - `Money` → `MoneyFormat::round`, ungrouped and without symbol (`2703.10`, IRT `2703`);
    - `Date` → `2026-11-02`;
    - empty `Text` stays empty.
- **`DocumentBuilder::build(input: &StatementInput) -> ExportDocument`** (`document/mod.rs`) assembles the header and calls one builder per section, in the Global Constraints order, as `SectionPlan` allows. This task adds three of them:
  - `InfoRows::rows(input) -> Vec<Row>`: Employee, Manager, Period (label), Filters (only when active), Currency (`code()`).
  - `StatementSection::build(input) -> Section`: sheet `Summary`, no print title, `print_header: false`. Its seven rows use the copy in Global Constraints:
    - required: `Minutes(whole(required_minutes))`; worked: `Minutes(worked_minutes)`;
    - difference: `PayDifference` label and `SignedMinutes`;
    - rate, regular and overtime as `Money`; the overtime label is `Overtime pay ({hm_rounded(overtime_minutes)} × {factor})`;
    - `Salary due` as `Money(total)` with `Strong`.
  - `SettingsSection::build(input) -> Section`: print title `Pay settings used`, `print_header: false`. Its rows are in Global Constraints; there is no `Deduct missing hours` row for hourly pay.
- Footer: `Made with Tallyhour · rate {MoneyFormat::format(hourly_rate)}/h · exact times` (rounding off) or `… · rounded to {n} min`.
- Tasks 4–9 add the remaining sections and the writers.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/document.rs
#[test]
fn statement_shows_the_working_for_the_spec_example() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    assert_eq!((doc.title.as_str(), doc.period_label.as_str(), doc.employee.as_str(), doc.manager.as_str()), ("Salary statement", "Nov 1 – Nov 30, 2026", "Alex Doe", "Sam Lee"));
    let rows = TableText::display(&doc.section(SectionKind::Statement).unwrap().table); // support: Vec<Vec<String>>
    assert_eq!(rows, [["Required hours", "145:00"], ["Worked hours", "150:45"], ["Extra hours", "+5:45"],
        ["Effective hourly rate", "$17.93"], ["Salary for hours worked (up to required)", "$2,600.00"],
        ["Overtime pay (5:45 × 1×)", "$103.10"], ["Salary due", "$2,703.10"]]);
    assert_eq!(doc.footer, "Made with Tallyhour · rate $17.93/h · exact times");
    assert!(doc.signature);
}
#[test]
fn settings_used_and_filters_are_printed() {
    let f = Fixture::spec();
    let mut input = f.input(ReportKind::Salary, Fixture::defaults());
    input.filters = AppliedFilters { project: Some("Platform API".into()), tag: None, billable: BillableFilter::Yes };
    let doc = DocumentBuilder::build(&input);
    assert_eq!(doc.filters.as_deref(), Some("Project: Platform API · Billable only"));
    let settings = TableText::display(&doc.section(SectionKind::Settings).unwrap().table);
    assert_eq!(settings, [["Pay", "Monthly salary, $2,600.00"], ["Required hours basis", "145h · default"],
        ["Overtime multiplier", "1×"], ["Deduct missing hours", "Yes"], ["Rounding", "Off"]]);
    let info = TableText::display_rows(&doc.info);
    assert_eq!(info[3], ["Filters", "Project: Platform API · Billable only"]);
}
#[test]
fn missing_hours_hourly_pay_irt_and_rounding() {
    let settings = Settings { pay_mode: PayMode::Hourly, amount: dec!(20000), currency: Currency::Irt, rounding: Rounding::Min15, ..Fixture::spec_settings() };
    let f = Fixture::with(settings, vec![Fixture::entry(1, None, &[], "short", utc(2026, 11, 2, 8, 0), 6000)]);
    let doc = DocumentBuilder::build(&f.input(ReportKind::Salary, Fixture::defaults()));
    let rows = TableText::display(&doc.section(SectionKind::Statement).unwrap().table);
    assert_eq!(rows[2], ["Missing hours", "−45:00"]);
    assert_eq!(rows[6], ["Salary due", "2,000,000 IRT"]);
    let settings = TableText::display(&doc.section(SectionKind::Settings).unwrap().table);
    assert_eq!(settings.len(), 4); // no deduct row for hourly pay
    assert_eq!(settings[0], ["Pay", "Hourly rate, 20,000 IRT"]);
    assert!(doc.footer.ends_with("rounded to 15 min"));
}
#[test]
fn an_empty_period_still_builds_a_statement() {
    let doc = DocumentBuilder::build(&Fixture::empty().input(ReportKind::Salary, Fixture::defaults()));
    let rows = TableText::display(&doc.section(SectionKind::Statement).unwrap().table);
    assert_eq!((rows[1][1].as_str(), rows[2][0].as_str()), ("0:00", "Missing hours"));
}
#[test]
fn cell_text_display_and_plain() {
    assert_eq!((CellText::display(&Cell::Money(dec!(2703.1), Currency::Usd)), CellText::plain(&Cell::Money(dec!(2703.1), Currency::Usd))), ("$2,703.10".into(), "2703.10".into()));
    assert_eq!((CellText::display(&Cell::Date(d(2026, 11, 2))), CellText::plain(&Cell::Date(d(2026, 11, 2)))), ("Nov 2".into(), "2026-11-02".into()));
    assert_eq!((CellText::display(&Cell::Text("".into())), CellText::plain(&Cell::Text("".into()))), ("—".into(), "".into()));
    assert_eq!(CellText::display(&Cell::Share(dec!(4115) / dec!(9045))), "45.5%");
}
```

  `TableText::display(&Table) -> Vec<Vec<String>>` and `TableText::display_rows(&[Row])` are test helpers in `tests/support/mod.rs` (built on `CellText::display`), as are `Fixture::spec_settings()` and `Fixture::entry(..)`. The hourly case: 6000 min at 20,000 IRT/h = 2,000,000 IRT; required 8700 min → 45:00 missing (whole hours, so rounding to 15 changes nothing).
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-export --test document -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the document types, `CellText`, `InfoRows`, `StatementSection`, `SettingsSection` and `DocumentBuilder` (statement and settings only for now).
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): export document with header, statement working and settings used"`

---

### Task 4: Group, weekly and entry tables

**Files:**
- Create: `crates/tallyhour-export/src/document/{group_section,weekly_section,entry_section}.rs`
- Modify: `src/document/mod.rs`, `src/constants/mod.rs`, `tests/document.rs`
- Test: `crates/tallyhour-export/tests/document.rs`

**Interfaces:**
- Consumes: Task 3 types; core `Group`, `WeeklyMatrix`, `ReportRow`.
- Produces:
  - **`GroupSection::build(input) -> Section`**: sheet `GroupNames::of(report.group_by).sheet`, `print_header: true`.
    - Columns: name (`print_width` 56), `Entries` (not printed), `Hours` (22, right), `Decimal hours` (not printed), `Share` (22, right).
    - Rows: one per `report.groups` (`Text(name)`, `Count`, `Minutes`, `DecimalHours`, `Share(group.share)`), then a `Total` row (entries total, worked minutes, `Share(1)`).
  - **`WeeklySection::build(input) -> Section`**: sheet `Weekly`.
    - `table`: name column, then one `Minutes` column per `weekly.columns[i].label`, then `Total`. One row per weekly row, then a `Total` row of `totals` and `total`.
    - `print_table`: `Week` (60) and `Hours` (40, right). One row per column label with its total, then `Total`.
  - **`EntrySection::build(input) -> Section`**: sheet `Entries`.
    - Rows: one per report row, oldest first (sort by `(date, start, entry_id)`). Cells: `Date`, `Time(start)`, `Time(end)`, `Minutes`, `DecimalHours`, `Text(project_name)`, `Text(description)`, `Text(tags joined ", ")`, `Bool(billable)`.
    - Print columns: Date 18, Description 44, Project 24, Duration 14 (right). Then a `Total` row with the duration sum in `Duration` and `Decimal hours`.
  - `DocumentBuilder` adds the three sections in order, as `SectionPlan` says.

- [ ] **Step 1: Write the failing tests** (added to `tests/document.rs`).

```rust
#[test]
fn group_table_hours_shares_and_total() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Summary, Fixture::defaults()));
    let groups = doc.section(SectionKind::Groups).unwrap();
    assert_eq!(groups.sheet, "Projects");
    assert_eq!(TableText::display(&groups.table), [
        ["No project", "1", "82:10", "82.17", "54.5%"],
        ["Platform API", "1", "68:35", "68.58", "45.5%"],
        ["Total", "2", "150:45", "150.75", "100.0%"]]);
    assert_eq!(TableText::headers(&groups.printed()), ["Project", "Hours", "Share"]);
}
#[test]
fn entries_are_oldest_first_with_every_column() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Detailed, Fixture::defaults()));
    let entries = doc.section(SectionKind::Entries).unwrap();
    let rows = TableText::plain(&entries.table);
    assert_eq!(rows[0], ["2026-11-02", "08:00", "20:35", "68:35", "68.58", "Platform API", "Rate limiter, \"v2\"", "backend", "Yes"]);
    assert_eq!(rows[1][..3], ["2026-11-09", "08:00", "18:10"]);
    assert_eq!(TableText::headers(&entries.printed()), ["Date", "Description", "Project", "Duration"]);
    assert_eq!(TableText::display(&entries.printed())[1][1], "—"); // the empty description
}
#[test]
fn weekly_matrix_and_its_printed_week_list() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::defaults()));
    let weekly = doc.section(SectionKind::Weekly).unwrap();
    assert_eq!(TableText::headers(&weekly.table), ["Project", "Nov 1", "Nov 2–8", "Nov 9–15", "Nov 16–22", "Nov 23–29", "Nov 30", "Total"]);
    assert_eq!(TableText::display(&weekly.printed())[2], ["Nov 9–15", "82:10"]);
    assert_eq!(TableText::display(&weekly.printed()).last().unwrap(), &["Total", "150:45"]);
}
#[test]
fn sections_follow_the_plan_and_spec_order() {
    let f = Fixture::spec();
    let doc = DocumentBuilder::build(&f.input(ReportKind::Weekly, Fixture::all_options()));
    let kinds: Vec<SectionKind> = doc.sections.iter().map(|s| s.kind).collect();
    assert_eq!(kinds, [SectionKind::Statement, SectionKind::Settings, SectionKind::Groups, SectionKind::Weekly, SectionKind::Entries]);
    let empty = DocumentBuilder::build(&Fixture::empty().input(ReportKind::Detailed, Fixture::defaults()));
    assert_eq!(TableText::plain(&empty.section(SectionKind::Entries).unwrap().table), [["Total", "", "", "0:00", "0.00", "", "", "", ""]]);
}
```

  `TableText::headers` and `TableText::plain` are support helpers. Empty cells in the totals row are `Text("")` (`—` in `display`, `""` in `plain`).
- [ ] **Step 2: Run it.** `--test document`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement** the three sections and wire them into `DocumentBuilder`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): group, weekly and entry tables"`

---

### Task 5: CSV writer

**Files:**
- Create: `crates/tallyhour-export/src/writers/{mod,csv_writer}.rs`, `tests/csv_writer.rs`
- Modify: `src/lib.rs`, `src/constants/mod.rs`
- Test: `crates/tallyhour-export/tests/csv_writer.rs`

**Interfaces:**
- Consumes: Task 3/4 `ExportDocument`, `CellText::plain`.
- Produces: **`CsvWriter::write(doc: &ExportDocument) -> Result<Vec<u8>, ExportError>`**:
  - one table, the kind's primary: `salary` → `doc.summary_table()`, `summary` → groups, `detailed` → entries, `weekly` → the weekly matrix (`table`, not `print_table`);
  - header row = column headers; rows with `RowStyle::Total` are skipped;
  - `csv::WriterBuilder` with `\n` terminators;
  - **formula guard:** a `Cell::Text` whose text starts with `=`, `+`, `-` or `@` is written with a leading `'` (`CSV_FORMULA_GUARD`). Other cell kinds never get it.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/csv_writer.rs
#[test]
fn summary_csv_header_matches_the_mockup() {
    let f = Fixture::spec();
    let text = Fixture::csv(&f, ReportKind::Summary); // support: CsvWriter over DocumentBuilder, as String
    assert_eq!(text, "Project,Entries,Hours,Decimal hours,Share\nNo project,1,82:10,82.17,54.5%\nPlatform API,1,68:35,68.58,45.5%\n");
}
#[test]
fn salary_csv_is_the_item_value_statement() {
    let lines: Vec<String> = Fixture::csv(&Fixture::spec(), ReportKind::Salary).lines().map(String::from).collect();
    assert_eq!(lines[0], "Item,Value");
    assert_eq!(lines[1..6], ["Employee,Alex Doe", "Manager,Sam Lee", "Period,\"Nov 1 – Nov 30, 2026\"", "Currency,USD", "Required hours,145:00"]);
    assert!(lines.contains(&"Extra hours,+5:45".to_string()));
    assert!(lines.contains(&"Salary due,2703.10".to_string()));
    assert!(lines.contains(&"Pay,\"Monthly salary, $2,600.00\"".to_string()));
}
#[test]
fn detailed_csv_quotes_and_guards_text() {
    let f = Fixture::with(Fixture::spec_settings(), vec![
        Fixture::entry(1, Some(1), &[1], "Rate limiter, \"v2\"\nline two", utc(2026, 11, 2, 8, 0), 60),
        Fixture::entry(2, None, &[], "=SUM(A1:A9)", utc(2026, 11, 3, 8, 0), 60),
        Fixture::entry(3, None, &[], "-fix", utc(2026, 11, 4, 8, 0), 60)]);
    let text = Fixture::csv(&f, ReportKind::Detailed);
    assert!(text.starts_with("Date,Start,End,Duration,Decimal hours,Project,Description,Tags,Billable\n"));
    assert!(text.contains("\"Rate limiter, \"\"v2\"\"\nline two\""));
    assert!(text.contains(",'=SUM(A1:A9),"));
    assert!(text.contains(",'-fix,"));
    assert!(!text.contains("Total"));
}
#[test]
fn weekly_csv_and_an_empty_period() {
    assert!(Fixture::csv(&Fixture::spec(), ReportKind::Weekly).starts_with("Project,Nov 1,Nov 2–8,Nov 9–15,Nov 16–22,Nov 23–29,Nov 30,Total\n"));
    assert_eq!(Fixture::csv(&Fixture::empty(), ReportKind::Detailed), "Date,Start,End,Duration,Decimal hours,Project,Description,Tags,Billable\n");
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour-export --test csv_writer -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** `CsvWriter` (and `writers/mod.rs` with the module declarations only; `Exporter` comes in Task 9).
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): CSV writer with formula guard"`

---

### Task 6: JSON writer (schema 1)

**Files:**
- Create: `crates/tallyhour-export/src/types/json_export.rs`, `src/writers/json_writer.rs`, `tests/json_writer.rs`
- Modify: `src/types/mod.rs`, `src/writers/mod.rs`
- Test: `crates/tallyhour-export/tests/json_writer.rs`

**Interfaces:**
- Consumes: `StatementInput`, `SectionPlan`, `FilterText`, `NumberText`, `PayDifference`, `PayLabels`, `MoneyFormat::round`.
- Produces: **`JsonWriter::write(input: &StatementInput) -> Result<Vec<u8>, ExportError>`** (`serde_json::to_vec_pretty`). The serde structs live in `types/json_export.rs`, borrowing where they can. Shape:
  - `schema: 1`, `generator: "Tallyhour"`, `report` (slug), `title`;
  - `period { start, end, label }`; `employee`, `manager`;
  - `filters { project, tag, billable ("any"|"yes"|"no"), text }`;
  - `settings { pay_mode, currency, amount, required_hours_default, required_note, overtime, deduct_missing, rounding }`, using core's serde names;
  - `totals { entries, worked_minutes, worked, worked_decimal_hours, required_minutes, required, difference_minutes, difference }`. Minutes are rounded integers; `difference_minutes` is signed;
  - `pay`, or `null` when the statement is not in the `SectionSet`: `{ hourly_rate, regular_label, regular_pay, overtime_minutes, overtime_factor, overtime_pay, total }`. Money is rounded `Decimal` strings (`"2703.10"`, IRT `"2703"`);
  - `groups`, or `null`: `{ by, rows: [{ key, name, subtitle, entries, minutes, hours, decimal_hours, share }] }`, with `share` = `NumberText::percent(share, 1)`;
  - `weekly`, or `null`: `{ columns: [{ start, end, label }], rows: [{ name, minutes: [..], total }], totals, total }`;
  - `entries`, or `null`: `[{ date, start, end, minutes, duration, decimal_hours, project, description, tags: [..], billable }]`, oldest first.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/json_writer.rs
#[test]
fn schema_one_with_period_settings_totals_and_pay() {
    let v = Fixture::json(&Fixture::spec(), ReportKind::Salary, Fixture::defaults()); // support: serde_json::Value
    assert_eq!((v["schema"].as_u64(), v["report"].as_str(), v["period"]["start"].as_str(), v["period"]["end"].as_str()), (Some(1), Some("salary-statement"), Some("2026-11-01"), Some("2026-11-30")));
    assert_eq!((v["settings"]["currency"].as_str(), v["settings"]["amount"].as_str(), v["settings"]["overtime"].as_str()), (Some("USD"), Some("2600"), Some("1")));
    assert_eq!((v["totals"]["worked_minutes"].as_i64(), v["totals"]["required_minutes"].as_i64(), v["totals"]["difference"].as_str()), (Some(9045), Some(8700), Some("+5:45")));
    assert_eq!((v["pay"]["hourly_rate"].as_str(), v["pay"]["overtime_pay"].as_str(), v["pay"]["total"].as_str()), (Some("17.93"), Some("103.10"), Some("2703.10")));
    assert_eq!(v["groups"]["rows"][1]["decimal_hours"].as_str(), Some("68.58"));
    assert!(v["entries"].is_null() && v["weekly"].is_null());
}
#[test]
fn sections_and_filters_follow_the_options() {
    let f = Fixture::spec();
    let mut input = f.input(ReportKind::Detailed, ExportOptions { salary: false, groups: false, entries: false, signature: false });
    input.filters = AppliedFilters { project: None, tag: Some("backend".into()), billable: BillableFilter::Any };
    let v: serde_json::Value = serde_json::from_slice(&JsonWriter::write(&input).unwrap()).unwrap();
    assert!(v["pay"].is_null() && v["groups"].is_null());
    assert_eq!(v["entries"][0]["tags"], serde_json::json!(["backend"]));
    assert_eq!(v["filters"]["text"].as_str(), Some("Tag: backend"));
}
#[test]
fn pretty_printed_and_empty_period() {
    let bytes = JsonWriter::write(&Fixture::empty().input(ReportKind::Detailed, Fixture::defaults())).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    assert!(text.starts_with("{\n  \"schema\": 1,"));
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["entries"], serde_json::json!([]));
}
```

- [ ] **Step 2: Run it.** `--test json_writer`. Expected: compile errors.
- [ ] **Step 3: Implement** the JSON types and `JsonWriter`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): JSON writer, schema 1"`

---

### Task 7: XLSX writer

**Files:**
- Create: `crates/tallyhour-export/src/writers/{xlsx_writer,xlsx_formats}.rs`, `tests/xlsx_writer.rs`
- Modify: `src/writers/mod.rs`, `src/constants/mod.rs`, `tests/support/mod.rs` (+ `XlsxReader`)
- Test: `crates/tallyhour-export/tests/xlsx_writer.rs`

**Interfaces:**
- Consumes: `ExportDocument`, `Cell`.
- Produces:
  - **`XlsxWriter::write(doc: &ExportDocument) -> Result<Vec<u8>, ExportError>`**:
    - one worksheet per document section, except that statement and settings share the `Summary` sheet (`doc.summary_table()`);
    - a bold header row, then the rows; `Strong` and `Total` rows are bold;
    - column widths: the first column 28, the others 14;
    - `Workbook::save_to_buffer`.
  - **`XlsxFormats`** (`xlsx_formats.rs`) owns the `rust_xlsxwriter::Format`s:
    - `header`, `bold`, `duration` (`[h]:mm`), `decimal` (`0.00`), `share` (`0.0%`), `date` (`yyyy-mm-dd`), `time` (`hh:mm`);
    - `money(currency)` → `"$"#,##0.00`, `"€"#,##0.00`, `#,##0 "IRT"`.
    - `write_cell(sheet, row, col, cell, bold)`:
      - `Text` → `write_string` (never a formula);
      - `Minutes` / `SignedMinutes` → number `abs(minutes) / 1440` with `duration`;
      - `DecimalHours` → `minutes / 60` with `decimal`; `Share` → fraction; `Money` → rounded amount; `Count` → number;
      - `Date` → `ExcelDateTime` from y/m/d with `date`; `Time` → from h/m with `time`;
      - `Bool` → `Yes` / `No` strings.
    - `f64` conversion happens here only (`Decimal::to_f64`), after the money is rounded.
  - Test support **`XlsxReader`**, reading back with the `zip` crate:
    - `sheet_names(bytes) -> Vec<String>` (from `xl/workbook.xml`, `<sheet name="…"`);
    - `cell(bytes, sheet: usize, at: &str) -> XlsxCell { shared_string: bool, value: String }` (from `xl/worksheets/sheet{n}.xml`, 1-based; `shared_string` = the `<c>` has `t="s"`);
    - `styles(bytes) -> String` (`xl/styles.xml`).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/xlsx_writer.rs
#[test]
fn one_sheet_per_section() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    assert_eq!(XlsxReader::sheet_names(&bytes), ["Summary", "Projects", "Entries"]);
    let weekly = Fixture::xlsx(&Fixture::spec(), ReportKind::Weekly, Fixture::defaults());
    assert_eq!(XlsxReader::sheet_names(&weekly), ["Summary", "Projects", "Weekly"]);
}
#[test]
fn hours_and_money_stay_numeric() {
    let bytes = Fixture::xlsx(&Fixture::spec(), ReportKind::Salary, Fixture::all_options());
    let hours = XlsxReader::cell(&bytes, 2, "C2"); // Projects: No project, Hours
    assert!(!hours.shared_string);
    assert!((hours.value.parse::<f64>().unwrap() - 4930.0 / 1440.0).abs() < 1e-9);
    assert!((XlsxReader::cell(&bytes, 2, "D2").value.parse::<f64>().unwrap() - 4930.0 / 60.0).abs() < 1e-9); // decimal hours as a number
    let styles = XlsxReader::styles(&bytes);
    assert!(styles.contains("[h]:mm") && styles.contains("0.0%") && styles.contains("&quot;$&quot;#,##0.00"));
    let salary_due = XlsxReader::find(&bytes, 1, "Salary due").unwrap(); // row of that label on Summary
    assert_eq!(XlsxReader::cell(&bytes, 1, &format!("B{salary_due}")).value, "2703.1");
}
#[test]
fn formula_like_text_is_a_string() {
    let f = Fixture::with(Fixture::spec_settings(), vec![Fixture::entry(1, None, &[], "=1+1", utc(2026, 11, 2, 8, 0), 60)]);
    let bytes = Fixture::xlsx(&f, ReportKind::Detailed, Fixture::defaults());
    let entries = XlsxReader::sheet_names(&bytes).iter().position(|n| n == "Entries").unwrap() + 1;
    assert!(XlsxReader::cell(&bytes, entries, "G2").shared_string);
}
#[test]
fn irt_money_format_and_an_empty_period() {
    let irt = Fixture::with(Settings { currency: Currency::Irt, ..Fixture::spec_settings() }, vec![]);
    assert!(XlsxReader::styles(&Fixture::xlsx(&irt, ReportKind::Salary, Fixture::defaults())).contains("#,##0 &quot;IRT&quot;"));
    assert_eq!(XlsxReader::sheet_names(&Fixture::xlsx(&Fixture::empty(), ReportKind::Detailed, Fixture::defaults())), ["Summary", "Projects", "Entries"]);
}
```

  `XlsxReader::find(bytes, sheet, text) -> Option<u32>` returns the 1-based row whose column A shared string equals `text` (read `xl/sharedStrings.xml`).
- [ ] **Step 2: Run it.** `--test xlsx_writer`. Expected: compile errors.
- [ ] **Step 3: Implement** `XlsxFormats`, `XlsxWriter` and the support reader.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): XLSX writer with numeric hours and money"`

---

### Task 8: PDF fonts and page layout

**Files:**
- Create: `crates/tallyhour-export/assets/fonts/{NotoSans-Regular.ttf,NotoSans-Bold.ttf,OFL.txt}`, `src/types/pdf_page.rs`, `src/pdf/{mod,fonts,text_fit,page_flow,table_layout,page_layout}.rs`, `tests/pdf_layout.rs`
- Modify: `src/types/mod.rs`, `src/constants/mod.rs`, `src/lib.rs`, `README.md` (one line)
- Test: `crates/tallyhour-export/tests/pdf_layout.rs`

**Interfaces:**
- **Fonts and license:**
  - Copy `/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf` and `NotoSans-Bold.ttf` (package `fonts-noto-core`, OFL 1.1).
  - `OFL.txt` = the line `Noto Sans — Copyright 2015-2020 Google LLC (https://notofonts.github.io). Bundled unmodified by Tallyhour for PDF exports.`, then the SIL OFL 1.1 text. The text runs from `This Font Software is licensed under the SIL Open Font License, Version 1.1.` to the end of `node_modules/@fontsource/inter/LICENSE`; the license body is identical for every OFL font.
  - `README.md` gains, under a `Credits` heading, `PDF exports embed Noto Sans (SIL Open Font License 1.1), see crates/tallyhour-export/assets/fonts/OFL.txt.`
- **Types** (`types/pdf_page.rs`):
  - `FontWeight` `Regular | Bold`; `Ink` `Text | Muted | Faint | Rule`, mapped to `#1B1F22`, `#4D565C`, `#6B747A` and `#D9DCDF` (mockup);
  - `PlacedText { x: f32, y: f32, size: f32, weight: FontWeight, ink: Ink, text: String }`, where `y` is the baseline;
  - `PlacedRule { x1: f32, x2: f32, y: f32, ink: Ink }`;
  - `LaidPage { texts: Vec<PlacedText>, rules: Vec<PlacedRule> }`.
- **Constants:** `PAGE_WIDTH 595.28`, `PAGE_HEIGHT 841.89`, `MARGIN 48.0`, `TITLE_SIZE 16.0`, `BODY_SIZE 9.0`, `SMALL_SIZE 8.0`, `ROW_HEIGHT 15.0`, `CELL_PADDING 4.0`, `SECTION_GAP 14.0`, `SIGNATURE_HEIGHT 48.0`, `FOOTER_Y` (= `PAGE_HEIGHT - MARGIN + 18`).
- **Classes:**
  - **`PdfFonts`** (`fonts.rs`):
    - `load() -> Result<PdfFonts, ExportError>` (`include_bytes!`, then `krilla::text::Font::new(Data::from(&'static [u8]), 0)`; skrifa `FontRef` for metrics);
    - `width(&self, text: &str, size: f32, weight: FontWeight) -> f32` (sum of `glyph_metrics(...).advance_width` over the charmap glyphs; an unmapped char measures as glyph 0);
    - `font(&self, weight) -> krilla::text::Font`.
  - **`TextFit::fit(fonts, text, size, weight, max_width) -> String`**: the text unchanged when it fits, else the longest prefix (whole chars) + `…` that fits. Newlines become spaces.
  - **`PageFlow`** (`page_flow.rs`) owns the pages and the cursor `y`:
    - `new()`, `ensure(height) -> bool` (starts a new page when `y + height > PAGE_HEIGHT - MARGIN`; true when it did), `advance(dy)`, `text(...)`, `rule(...)`;
    - `finish(footer: &str) -> Vec<LaidPage>`: puts the footer (Faint, `SMALL_SIZE`) on the left of every page and `Page {n} of {m}` on the right.
  - **`TableLayout::place(flow, fonts, table: &Table, header: bool)`**:
    - column x positions from `print_width` percent of the content width (`PAGE_WIDTH - 2 × MARGIN`);
    - every cell is `TextFit` to its column minus padding; right-aligned cells end at the column's right edge minus padding;
    - the header row is Bold and Muted with a rule below; `Strong` and `Total` rows are Bold, with a rule above `Total`;
    - when `ensure(ROW_HEIGHT)` starts a new page, the header row is placed again first.
  - **`PageLayout::lay_out(doc: &ExportDocument, fonts: &PdfFonts) -> Vec<LaidPage>`**:
    - header: the title (Bold, `TITLE_SIZE`), the period label (Muted) and the `Filters: …` line; on the right, the employee and `To: {manager}`, right-aligned;
    - then each section's `printed()` table in document order, with its `print_title` (Bold, `SMALL_SIZE`, Muted) when set;
    - then, when `doc.signature`, the signature block: two rules side by side with `Employee signature` / `Manager approval` (Muted) under them, after `ensure(SIGNATURE_HEIGHT)` so it never splits;
    - `finish(doc.footer)`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/pdf_layout.rs
#[test]
fn one_page_statement_in_spec_order() {
    let pages = Fixture::layout(&Fixture::spec(), ReportKind::Salary, Fixture::defaults()); // support: DocumentBuilder + PageLayout
    assert_eq!(pages.len(), 1);
    for text in ["Salary statement", "Nov 1 – Nov 30, 2026", "Alex Doe", "To: Sam Lee", "Salary due", "$2,703.10",
                 "Pay settings used", "Employee signature", "Manager approval",
                 "Made with Tallyhour · rate $17.93/h · exact times", "Page 1 of 1"] {
        assert!(LaidText::find(&pages, text).is_some(), "missing {text}");
    }
    let y = |t: &str| LaidText::find(&pages, t).unwrap().1.y;
    assert!(y("Required hours") < y("Pay settings used") && y("Pay settings used") < y("Project") && y("Project") < y("Employee signature"));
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
    let f = Fixture::many_entries(120); // support: 120 one-hour entries across November
    let pages = Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults());
    assert!(pages.len() >= 3);
    for page in &pages {
        if page.texts.iter().any(|t| t.text.starts_with("Entry ")) {
            assert!(page.texts.iter().any(|t| t.text == "Description"), "header repeated");
        }
        assert!(page.texts.iter().filter(|t| !t.text.starts_with("Made with") && !t.text.starts_with("Page ")).all(|t| t.y <= 841.89 - 48.0));
    }
    assert!(LaidText::find(&pages, &format!("Page {n} of {n}", n = pages.len())).is_some());
}
#[test]
fn long_descriptions_are_cut_to_their_column() {
    let fonts = PdfFonts::load().unwrap();
    let long = "Refactor ".repeat(40);
    let f = Fixture::with(Fixture::spec_settings(), vec![Fixture::entry(1, None, &[], &long, utc(2026, 11, 2, 8, 0), 60)]);
    let pages = Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults());
    let cut = pages[0].texts.iter().find(|t| t.text.starts_with("Refactor")).unwrap();
    assert!(cut.text.ends_with('…'));
    assert!(fonts.width(&cut.text, cut.size, cut.weight) <= (595.28 - 96.0) * 0.44 - 8.0 + 0.01);
}
#[test]
fn the_signature_block_stays_together() {
    for n in 30..=70 {
        let pages = Fixture::layout(&Fixture::many_entries(n), ReportKind::Salary, Fixture::all_options());
        let (left_page, left) = LaidText::find(&pages, "Employee signature").unwrap();
        let (right_page, _) = LaidText::find(&pages, "Manager approval").unwrap();
        assert_eq!(left_page, right_page, "{n} entries");
        assert!(left.y <= 841.89 - 48.0);
    }
}
#[test]
fn text_outside_the_font_does_not_panic() {
    let f = Fixture::with(Fixture::spec_settings(), vec![Fixture::entry(1, None, &[], "گزارش ماهانه 👋", utc(2026, 11, 2, 8, 0), 60)]);
    assert_eq!(Fixture::layout(&f, ReportKind::Detailed, Fixture::defaults()).len(), 1);
}
```

  `LaidText::find(pages, text) -> Option<(usize, &PlacedText)>` (page index, text) and `Fixture::many_entries(n)` are support helpers. Entry `i` lasts 60 minutes, starts at `utc(2026, 11, 1 + i % 30, 8, 0)` and is described `Entry {i}`.
- [ ] **Step 2: Run it.** `--test pdf_layout`. Expected: compile errors.
- [ ] **Step 3: Implement** the font files and license, `PdfFonts`, `TextFit`, `PageFlow`, `TableLayout` and `PageLayout`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add crates/tallyhour-export README.md && git commit -m "feat(export): PDF fonts and A4 page layout with tables, page breaks and signature"`

---

### Task 9: PDF renderer, the exporter and text previews

**Files:**
- Create: `crates/tallyhour-export/src/pdf/renderer.rs`, `src/writers/text_preview.rs`, `tests/{pdf_writer,text_preview,samples}.rs`
- Modify: `src/pdf/mod.rs`, `src/writers/mod.rs`, `src/lib.rs`, `src/constants/mod.rs`
- Test: `crates/tallyhour-export/tests/{pdf_writer,text_preview}.rs`

**Interfaces:**
- Consumes: Tasks 3–8.
- Produces:
  - **`PdfRenderer::render(pages: &[LaidPage], fonts: &PdfFonts, title: &str) -> Result<Vec<u8>, ExportError>`**:
    - a `krilla::Document` with `Metadata::default().title(title).creator("Tallyhour")`;
    - per page, `start_page_with(PageSettings::from_wh(PAGE_WIDTH, PAGE_HEIGHT))`;
    - texts via `surface.draw_text(Point::from_xy(x, y), font, size, text, false, TextDirection::Auto)` with the ink as fill; rules as 0.75 pt stroked lines. krilla's origin is the top-left corner, as in the layout.
  - **`PdfWriter::write(doc: &ExportDocument) -> Result<Vec<u8>, ExportError>`** = `PdfFonts::load` → `PageLayout::lay_out` → `PdfRenderer::render`.
  - **`Exporter::write(format: ExportFormat, input: &StatementInput) -> Result<Vec<u8>, ExportError>`** (`writers/mod.rs`): builds the document once, then CSV, XLSX or PDF on it; JSON on the input.
  - **`TextPreview::of(format: ExportFormat, input: &StatementInput) -> Result<Option<String>, ExportError>`**:
    - `Pdf` → `None`;
    - `Csv` / `Json` → the writer's UTF-8 output;
    - `Xlsx` → per sheet `[{sheet}]`, then its rows as `CellText::display` joined by tabs, with a blank line between sheets;
    - each capped at `PREVIEW_MAX_LINES = 60`, followed by `…`.
  - `tests/samples.rs`, one `#[ignore]` test `write_samples`: writes the spec fixture as `salary.pdf` (all options), `summary.xlsx`, `detailed.csv` and `salary.json` into `$TALLYHOUR_SAMPLES_DIR` (Task 15 opens them).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/pdf_writer.rs
#[test]
fn a_pdf_is_produced_with_the_font_embedded() {
    let bytes = Exporter::write(ExportFormat::Pdf, &Fixture::spec().input(ReportKind::Salary, Fixture::all_options())).unwrap();
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.trim_ascii_end().ends_with(b"%%EOF"));
    assert!(bytes.windows(9).any(|w| w == b"/FontFile"));
    assert!(bytes.len() < 150_000, "font is subset, got {} bytes", bytes.len());
}
#[test]
fn empty_and_unusual_text_still_render() {
    assert!(Exporter::write(ExportFormat::Pdf, &Fixture::empty().input(ReportKind::Salary, Fixture::defaults())).unwrap().starts_with(b"%PDF-"));
    let f = Fixture::with(Fixture::spec_settings(), vec![Fixture::entry(1, None, &[], "گزارش 👋 − × €", utc(2026, 11, 2, 8, 0), 60)]);
    assert!(Exporter::write(ExportFormat::Pdf, &f.input(ReportKind::Detailed, Fixture::defaults())).unwrap().starts_with(b"%PDF-"));
}

// tests/text_preview.rs
#[test]
fn previews_per_format() {
    let f = Fixture::spec();
    let input = f.input(ReportKind::Summary, Fixture::defaults());
    assert_eq!(TextPreview::of(ExportFormat::Pdf, &input).unwrap(), None);
    assert!(TextPreview::of(ExportFormat::Csv, &input).unwrap().unwrap().starts_with("Project,Entries,Hours,Decimal hours,Share\n"));
    assert!(TextPreview::of(ExportFormat::Json, &input).unwrap().unwrap().starts_with("{\n  \"schema\": 1,"));
    let xlsx = TextPreview::of(ExportFormat::Xlsx, &input).unwrap().unwrap();
    assert!(xlsx.starts_with("[Summary]\nItem\tValue\nEmployee\tAlex Doe\n"));
    assert!(xlsx.contains("\n\n[Projects]\nProject\tEntries\tHours\tDecimal hours\tShare\nNo project\t1\t82:10\t82.17\t54.5%\n"));
}
#[test]
fn long_previews_are_capped_at_sixty_lines() {
    let f = Fixture::many_entries(120);
    let text = TextPreview::of(ExportFormat::Csv, &f.input(ReportKind::Detailed, Fixture::defaults())).unwrap().unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!((lines.len(), *lines.last().unwrap()), (61, "…"));
}
```

- [ ] **Step 2: Run them, one at a time.** `--test pdf_writer`, then `--test text_preview`. Expected: compile errors.
- [ ] **Step 3: Implement** `PdfRenderer`, `PdfWriter`, `Exporter`, `TextPreview` and the ignored sample test.
- [ ] **Step 4: Run both again.** Expected: PASS. Then `cargo clippy -p tallyhour-export --all-targets -- -D warnings` and `cargo fmt --all --check`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(export): PDF renderer, exporter and text previews"`

---

### Task 10: Export service in the app

**Files:**
- Create: `src-tauri/src/types/{export_request,export_preview,export_saved}.rs`, `src-tauri/src/views/{applied_filters_mapper,export_preview_mapper}.rs`, `src-tauri/src/services/export_service.rs`, `src-tauri/tests/export_service.rs`
- Modify: `src-tauri/Cargo.toml` (`tallyhour-export = { path = "../crates/tallyhour-export", features = ["ts"] }`), `src-tauri/src/{types,views,services}/mod.rs`, `src-tauri/src/errors/app_error.rs`, `src-tauri/src/constants/mod.rs`, `src-tauri/tests/support/mod.rs`
- Test: `src-tauri/tests/export_service.rs`

**Interfaces:**
- Consumes: plan 4 `ReportSource::{load, build}`, `ReportQueryParser::{period, filter}`, `RequiredNoteMapper::note`; Task 9 `Exporter`, `TextPreview`, `DocumentBuilder`, `CellText`, `SectionPlan`, `ExportFileName`.
- **Types** (TS export):
  - `ExportRequest { period: PeriodInput, filter: ReportFilterInput, group_by: GroupBy, format: ExportFormat, kind: ReportKind, options: ExportOptions }`;
  - `PreviewColumn { header: String, right: bool, width: u8 }`; `PreviewRow { cells: Vec<String>, strong: bool }`;
  - `PreviewTable { title: Option<String>, header: bool, columns: Vec<PreviewColumn>, rows: Vec<PreviewRow>, note: Option<String> }`;
  - `PagePreview { title: String, period_label: String, employee: String, manager_line: String, filters: Option<String>, tables: Vec<PreviewTable>, signature: Vec<String>, footer: String }`. `manager_line` is `To: {manager}` or `""`; `signature` is the two labels, or empty;
  - `ExportPreview { file_name: String, locked: Option<ExportOptionKey>, page: Option<PagePreview>, text: Option<String> }`;
  - `ExportSaved { file_name: String, path: String }`.
- **`AppliedFiltersMapper::of(filter: &ReportFilter, projects: &[Project], tags: &[Tag]) -> Result<AppliedFilters, AppError>`**: names by id; an unknown id → `AppError::NotFound`.
- **`ExportPreviewMapper::page(doc: &ExportDocument) -> PagePreview`**:
  - each section's `printed()` table as display text; `strong` for `Strong` and `Total` rows;
  - the entries table keeps its first `PREVIEW_ENTRY_ROWS = 14` data rows plus the total row, with `note` = `… and {n} more entries` when rows were cut.
- **`ExportService<'a>::new(db: &'a Database, zone: &'a dyn LocalZone)`:**
  - `file_name(request: &ExportRequest) -> Result<String, AppError>` (static; period parse + `ExportFileName::of`);
  - `preview(&self, request) -> Result<ExportPreview, AppError>`: `page` for PDF, `text` otherwise; `locked` = `SectionPlan::locked(kind)`;
  - `write_to(&self, request, path: &Path) -> Result<ExportSaved, AppError>`: `Exporter::write`, then `std::fs::write`. Its error → `AppError::Io`. `file_name` in the result = the path's file name.
  - A private `with_input<T>(&self, request, f: impl FnOnce(&StatementInput) -> Result<T, AppError>)` holds the shared load/build path:
    - `ReportSource::load`, then `source.build(period, filter, group_by, zone)`;
    - `required_note = RequiredNoteMapper::note(&period, &source.required).text`.
- `impl From<ExportError> for AppError` → `Internal(error.to_string())`.
- Support: `ReportStore::exports(&self) -> ExportService<'_>` and `support::export_request(start, end, format, kind) -> ExportRequest` (no filter, group by project, options salary/groups/signature on, entries off).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/export_service.rs — ReportStore (UTC+3:30), monthly 2600 / 145, your_name "Alex Doe", manager_name "Sam Lee"
#[test]
fn the_pdf_preview_matches_the_reports_view() {
    let store = ReportStore::new(&named(monthly()));
    store.entry("work", None, &[], utc(2026, 11, 2, 8, 0), 9045);
    let preview = store.exports().preview(&export_request("2026-11-01", "2026-11-30", ExportFormat::Pdf, ReportKind::Salary)).unwrap();
    assert_eq!((preview.file_name.as_str(), preview.locked, preview.text.is_none()), ("tallyhour-salary-statement-2026-11-01_2026-11-30.pdf", Some(ExportOptionKey::Salary), true));
    let page = preview.page.unwrap();
    assert_eq!((page.title.as_str(), page.manager_line.as_str(), page.signature.len()), ("Salary statement", "To: Sam Lee", 2));
    let statement = &page.tables[0];
    let report = store.service().report(&query("2026-11-01", "2026-11-30")).unwrap();
    assert_eq!(statement.rows.last().unwrap().cells, ["Salary due".to_string(), format!("${}", report.kpis.salary.amount)]);
    assert_eq!(statement.rows[1].cells[1], report.total_hours);
}
#[test]
fn filters_and_group_by_come_from_the_request() {
    let store = ReportStore::new(&named(monthly()));
    let api = store.project("Platform API");
    store.entry("a", Some(api), &[], utc(2026, 11, 2, 8, 0), 120);
    store.entry("b", None, &[], utc(2026, 11, 3, 8, 0), 60);
    let request = ExportRequest { filter: only_project(api), format: ExportFormat::Csv, kind: ReportKind::Summary,
        ..export_request("2026-11-01", "2026-11-30", ExportFormat::Csv, ReportKind::Summary) };
    let text = store.exports().preview(&request).unwrap().text.unwrap();
    assert_eq!(text, "Project,Entries,Hours,Decimal hours,Share\nPlatform API,1,2:00,2.00,100.0%\n");
    let pdf = store.exports().preview(&ExportRequest { format: ExportFormat::Pdf, ..request }).unwrap().page.unwrap();
    assert_eq!(pdf.filters.as_deref(), Some("Project: Platform API"));
}
#[test]
fn preview_caps_entries_at_fourteen() {
    let store = ReportStore::new(&named(monthly()));
    for day in 2..=21 { store.entry("x", None, &[], utc(2026, 11, day, 8, 0), 60); }
    let request = ExportRequest { options: ExportOptions { salary: false, groups: false, entries: true, signature: false },
        ..export_request("2026-11-01", "2026-11-30", ExportFormat::Pdf, ReportKind::Detailed) };
    let entries = store.exports().preview(&request).unwrap().page.unwrap().tables.pop().unwrap();
    assert_eq!((entries.rows.len(), entries.note.as_deref()), (15, Some("… and 6 more entries")));
}
#[test]
fn write_to_saves_the_bytes_or_reports_io() {
    let store = ReportStore::new(&named(monthly()));
    let dir = tempdir();
    let path = dir.path().join("out.json");
    let saved = store.exports().write_to(&export_request("2026-11-01", "2026-11-30", ExportFormat::Json, ReportKind::Salary), &path).unwrap();
    assert_eq!(saved.file_name, "out.json");
    assert!(std::fs::read_to_string(&path).unwrap().starts_with("{\n  \"schema\": 1,"));
    let missing = dir.path().join("gone").join("out.json");
    assert!(matches!(store.exports().write_to(&export_request("2026-11-01", "2026-11-30", ExportFormat::Json, ReportKind::Salary), &missing), Err(AppError::Io(_))));
}
#[test]
fn bad_periods_and_unknown_filters_are_refused() {
    let store = ReportStore::new(&monthly());
    assert_eq!(store.exports().preview(&export_request("2026-11-30", "2026-11-01", ExportFormat::Pdf, ReportKind::Salary)).unwrap_err(), AppError::InvalidInput("Pick a valid period".into()));
    let unknown = ExportRequest { filter: only_project(999), ..export_request("2026-11-01", "2026-11-30", ExportFormat::Pdf, ReportKind::Salary) };
    assert_eq!(store.exports().preview(&unknown).unwrap_err(), AppError::NotFound);
}
```

  `support::named(settings) -> Settings` sets `your_name "Alex Doe"` and `manager_name "Sam Lee"`.
- [ ] **Step 2: Run it.** `free -m`, then `cargo test -p tallyhour --test export_service -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, the two mappers, `ExportService` and the error conversion.
- [ ] **Step 4: Run it again, then `--test report_service`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): export service with page and text previews"`

---

### Task 11: Export commands, the save dialog and generated types

**Files:**
- Create: `src-tauri/src/commands/exports.rs`, `src-tauri/src/services/save_picker.rs`
- Modify: `Cargo.toml` (workspace `tauri-plugin-dialog`), `src-tauri/Cargo.toml`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/services/mod.rs`, `src-tauri/src/app/{command_registry,app_builder}.rs`, `src-tauri/tests/ipc.rs`, `ui/src/types/generated/*`
- Test: `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Task 10.
- Produces:
  - **`SavePicker<R: Runtime>::new(app: AppHandle<R>)`**; `async fn pick(&self, file_name: String, format: ExportFormat) -> Result<Option<PathBuf>, AppError>`:
    - `tauri::async_runtime::spawn_blocking` around `app.dialog().file().set_file_name(file_name).add_filter(format.label(), &[format.extension()]).blocking_save_file()`;
    - `FilePath::into_path` errors and join errors → `AppError::Io`.
    - No capability change: the dialog is opened from Rust, not from the webview.
  - **Commands** (`commands/exports.rs`, `rename_all = "snake_case"`):
    - `export_preview(state, request: ExportRequest) -> Result<ExportPreview, AppError>` (`state.with_db`, zone `SystemZone`).
    - `async export_file<R: Runtime>(app: AppHandle<R>, state: State<'_, AppState>, request: ExportRequest) -> Result<Option<ExportSaved>, AppError>`:
      - `ExportService::file_name` → `SavePicker::pick` (no database lock held while the dialog is open);
      - `None` → `Ok(None)`;
      - `Some(path)` → `state.with_db(|db| ExportService::new(db, &SystemZone).write_to(&request, &path)).map(Some)`.
  - `CommandRegistry` gains `exports::export_preview` and `exports::export_file`; `AppBuilder` adds `.plugin(tauri_plugin_dialog::init())` after window-state.

- [ ] **Step 1: Write the failing test.**

```rust
// tests/ipc.rs
#[test]
fn export_preview_round_trips() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let _: EntryView = ipc.call("create_entry", json!({ "fields": { "description": "x", "project_id": null, "tag_ids": [], "billable": true }, "span": { "date": "2026-11-02", "from": "09:00", "to": "17:00" } }));
    let request = json!({ "period": { "start": "2026-11-01", "end": "2026-11-30" }, "filter": { "project_id": null, "tag_id": null, "billable": "any" },
        "group_by": "project", "format": "csv", "kind": "summary", "options": { "salary": true, "groups": true, "entries": false, "signature": true } });
    let preview: ExportPreview = ipc.call("export_preview", json!({ "request": request }));
    assert_eq!(preview.file_name, "tallyhour-summary-2026-11-01_2026-11-30.csv");
    assert_eq!(preview.locked, Some(ExportOptionKey::Groups));
    assert!(preview.text.unwrap().starts_with("Project,Entries,Hours,Decimal hours,Share\nNo project,1,8:00,8.00,100.0%"));
}
```

  `export_file` is not called over IPC: the mock runtime has no dialog plugin. Task 10 covers its write path, and Task 15 the dialog.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test ipc -- --test-threads=1`. Expected: FAIL (unknown command).
- [ ] **Step 3: Implement** `SavePicker`, the commands, the registry entries and the plugin.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Regenerate and lint.** `pnpm types`, then `pnpm lint:rust`.
  - Expected new files in `ui/src/types/generated/`: `ExportFormat`, `ReportKind`, `ExportOptions`, `ExportOptionKey`, `ExportRequest`, `PreviewColumn`, `PreviewRow`, `PreviewTable`, `PagePreview`, `ExportPreview`, `ExportSaved`.
  - No `bigint`. Clippy and fmt clean.
- [ ] **Step 6: Commit.** `git commit -m "feat(app): export preview and save commands with the system save dialog"`

---

### Task 12: UI bridge and the export store

**Files:**
- Create: `ui/src/services/ExportService.ts`, `ui/src/stores/ExportStore.ts`, `ui/src/types/export.ts`, `ui/src/constants/export.ts`, `ui/src/stores/__tests__/support/FakeExportApi.ts`, `ui/src/test/ExportFixture.ts`
- Modify: `ui/src/constants/{commands,messages}.ts`, `ui/src/types/{api,reports}.ts`, `ui/src/stores/ReportsStore.ts`
- Test: `ui/src/services/__tests__/ExportService.test.ts`, `ui/src/stores/__tests__/{ExportStore,ReportsStore}.test.ts`

**Interfaces:**
- Consumes: Task 11 commands and generated types; `ErrorReporter.run`; `ToastStore`.
- Produces:
  - `COMMANDS` gains `exportPreview: "export_preview"` and `exportFile: "export_file"`.
  - `types/api.ts`:

    ```ts
    export interface ExportApi {
      preview(request: ExportRequest): Promise<ExportPreview>;
      save(request: ExportRequest): Promise<ExportSaved | null>;
    }
    ```

    `ExportService` sends `{ request }` to both commands.
  - `types/reports.ts`: `ReportScope = { period: PeriodInput; filter: ReportFilterInput; group_by: GroupBy }`. `ReportsStore.scope(): ReportScope | null` returns the current period, filter and group-by, or `null` before a period exists.
  - `types/export.ts`: `FormatOption = { value: ExportFormat; label: string }`, `KindOption = { value: ReportKind; label: string }`.
  - `constants/export.ts` (data only):
    - `FORMAT_OPTIONS` (`pdf` PDF, `xlsx` Excel, `csv` CSV, `json` JSON); `KIND_OPTIONS` (`salary` Salary statement, `summary` Summary, `detailed` Detailed, `weekly` Weekly);
    - `DEFAULT_FORMAT: ExportFormat = "pdf"`, `DEFAULT_KIND: ReportKind = "salary"`;
    - `DEFAULT_EXPORT_OPTIONS: ExportOptions = { salary: true, groups: true, entries: false, signature: true }`;
    - `EXPORT_TEXT` (dialog copy of Global Constraints, with `groupsOption(noun)` returning `Hours by ${noun}`).
  - `MESSAGES`: `exportSoon` is removed; `exportSaved(fileName)` returns `Saved ${fileName}`.
  - **`ExportStore(api: ExportApi, scope: () => ReportScope | null, toasts: ToastStore)`:**
    - Readables: `open: Readable<boolean>`, `format: Readable<ExportFormat>`, `kind: Readable<ReportKind>`, `options: Readable<ExportOptions>`, `preview: Readable<ExportPreview | null>`, `saving: Readable<boolean>`.
    - `show(): Promise<void>`: does nothing while `scope()` is `null`; otherwise opens and refreshes. Choices persist between openings in a session.
    - `hide(): void`.
    - `setFormat(format)`, `setKind(kind)`, `toggle(key: ExportOptionKey)`: each updates its choice and refreshes when open.
    - `save(): Promise<void>`:
      - `saving` is true while the call runs;
      - a result: `toasts.show(MESSAGES.exportSaved(result.file_name))` and `hide()`;
      - `null` (cancelled): nothing;
      - a failure: `ErrorReporter` toast, and the dialog stays open.
    - **Latest wins** for previews, as in `ReportsStore.fetch`.
  - `ExportFixture.preview(patch?)` / `ExportFixture.page()`: the Task 10 page for the spec example (statement rows of Task 3, a `Project`/`Hours`/`Share` table with `No project` 82:10 54.5 % and `Platform API` 68:35 45.5 %, signature labels, footer). `FakeExportApi` has a `vi.fn` per method; `preview` resolves `ExportFixture.preview()` and `save` resolves `{ file_name: "tallyhour-salary-statement-2026-11-01_2026-11-30.pdf", path: "/home/u/tallyhour-salary-statement-2026-11-01_2026-11-30.pdf" }`.

- [ ] **Step 1: Write the failing tests.**

```ts
// ExportService.test.ts
it("invokes the export commands with the request", async () => {
  const calls = IpcRecorder.start(null);
  const s = new ExportService();
  await s.preview(request); await s.save(request);
  expect(calls).toEqual([["export_preview", { request }], ["export_file", { request }]]);
});

// ExportStore.test.ts — scope = { period: nov, filter: EMPTY_FILTER, group_by: "project" }
it("opens with the Reports scope and the default choices", async () => {
  const store = new ExportStore(api, () => scope, toasts);
  await store.show();
  expect(get(store.open)).toBe(true);
  expect(api.preview).toHaveBeenLastCalledWith({ ...scope, format: "pdf", kind: "salary", options: DEFAULT_EXPORT_OPTIONS });
  expect(get(store.preview)?.file_name).toBe("tallyhour-salary-statement-2026-11-01_2026-11-30.pdf");
});
it("does not open before Reports has a period", async () => {
  const store = new ExportStore(api, () => null, toasts);
  await store.show();
  expect(get(store.open)).toBe(false); expect(api.preview).not.toHaveBeenCalled();
});
it("each choice refetches and the last answer wins", async () => {
  await store.show();
  let releaseSlow!: (v: ExportPreview) => void;
  api.preview.mockImplementationOnce(() => new Promise((r) => (releaseSlow = r)));
  const slow = store.setFormat("csv");
  api.preview.mockResolvedValueOnce(ExportFixture.preview({ file_name: "new.json" }));
  await store.setFormat("json");
  releaseSlow(ExportFixture.preview({ file_name: "old.csv" })); await slow;
  expect(get(store.preview)?.file_name).toBe("new.json");
  await store.toggle("entries");
  expect(api.preview).toHaveBeenLastCalledWith(expect.objectContaining({ format: "json", options: { ...DEFAULT_EXPORT_OPTIONS, entries: true } }));
});
it("saving toasts the file and closes; a cancelled dialog does nothing", async () => {
  await store.show(); await store.save();
  expect(get(toasts.current)?.message).toBe("Saved tallyhour-salary-statement-2026-11-01_2026-11-30.pdf");
  expect(get(store.open)).toBe(false);
  api.save.mockResolvedValueOnce(null); toasts.dismiss();
  await store.show(); await store.save();
  expect(get(store.open)).toBe(true); expect(get(toasts.current)).toBeNull();
});
it("a failed save shows the error and keeps the dialog open", async () => {
  api.save.mockRejectedValueOnce({ code: "invalid_input", message: "Pick a valid period" });
  await store.show(); await store.save();
  expect(get(toasts.current)?.message).toBe("Pick a valid period");
  expect([get(store.open), get(store.saving)]).toEqual([true, false]);
});
it("keeps choices between openings", async () => {
  await store.show(); await store.setKind("weekly"); store.hide(); await store.show();
  expect(api.preview).toHaveBeenLastCalledWith(expect.objectContaining({ kind: "weekly" }));
});

// ReportsStore.test.ts
it("exposes its scope for exports", async () => {
  expect(reports.scope()).toBeNull();
  await reports.load(); await reports.setFilter({ project_id: 1 }); await reports.setGroupBy("tag");
  expect(reports.scope()).toEqual({ period: nov, filter: { ...EMPTY_FILTER, project_id: 1 }, group_by: "tag" });
});
```

  (Use the toast accessor and the dismiss method `ToastStore` already has; adapt the names if they differ.)
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the bridge, types, constants, `ReportsStore.scope`, `ExportStore`, the fixture and the fake.
- [ ] **Step 4: Run the three files again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): export bridge and store with latest-wins previews"`

---

### Task 13: Export dialog and the page preview

**Files:**
- Create: `ui/src/components/DialogHead.svelte`, `ui/src/screens/reports/{ExportDialog,ExportPreviewPane,PagePreview}.svelte`
- Modify: `ui/src/components/{Dialog,Checkbox}.svelte`
- Test: `ui/src/screens/reports/__tests__/{ExportDialog,PagePreview}.test.ts`; reruns: `ui/src/components/__tests__/{Dialog,Toggles}.test.ts`

**Interfaces:**
- Consumes: Task 12 store, constants and fixture; `Segmented`, `Checkbox`, `Button`.
- Produces:
  - **`DialogHead.svelte`** `{ title: string; onclose: () => void }`: the `h2` plus the `Close` `IconButton`, moved out of `Dialog`. `Dialog` renders it unless `flush`.
  - **`Dialog`** gains `flush?: boolean` (default false). Flush means no padding, no gap and no built-in head; the content brings its own `DialogHead`. Escape and focus behavior are unchanged.
  - **`Checkbox`** gains `disabled?: boolean` (passed to the input; the row gets `opacity: .6`).
  - **`PagePreview.svelte`** `{ page: PagePreview }`, with fixed paper colors from the mockup (not theme variables):
    - white card (`max-width: 440px`, padding `26px 26px 22px`, radius 4px, the mockup shadow, 10px, gap 12px);
    - header row: title (Space Grotesk 16px bold) and period (`#4d565c`) on the left; employee and `manager_line` right-aligned;
    - the `filters` line when set;
    - each table as the mockup `.pt`: an optional title (bold 9px muted); `thead` only when `header`; column widths from `width`%; right alignment; `strong` rows bold; the `note` (`#6b747a`) below;
    - the signature row (two flex cells with a top rule) when `signature` is not empty; the footer at 9px `#6b747a`.
  - **`ExportPreviewPane.svelte`** `{ preview: ExportPreview | null }`: the right pane (`var(--raise)`, padding 22px, centered). It shows `PagePreview` when `page` is set, else `<pre class="mono">` with `text` (mockup styles: max-height 520px, `var(--panel)`, 11px, line-height 1.5).
  - **`ExportDialog.svelte`** `{ store: ExportStore; periodLabel: string; groupBy: GroupBy; onchangeperiod: () => void }`:
    - `Dialog` (`flush`, `maxWidth "1000px"`, title `Export report`, `open` from `store.open`, `onclose` → `store.hide()`) with a wrapping flex row:
      - left pane (`flex: 1 1 320px`, padding `22px 24px`, gap 16px): `DialogHead`; `Format` and `Report` labels with `Segmented`s (arias `Format`, `Report`);
      - the `Period` button (`.btn`, full width, space-between): `periodLabel`, then `Change` in accent, which calls `onchangeperiod`;
      - four `Checkbox`es from `$options`. The groups label is `EXPORT_TEXT.groupsOption(ReportsCopy.groupColumn(groupBy).toLowerCase())`. The locked key (`$preview?.locked`) is shown checked and `disabled`;
      - the muted 12px line with the file name from `$preview?.file_name ?? ""`;
      - a buttons row (`margin-top: auto`): primary `Download {format label}` (flex 1, disabled while `$saving`), then `Close`;
      - right: `ExportPreviewPane`.

- [ ] **Step 1: Write the failing tests.**

```ts
// ExportDialog.test.ts — FakeExportApi; store shown before render
it("shows the choices, the period and the page preview", async () => {
  const { getByRole, getByText } = render(ExportDialog, { store, periodLabel: "Nov 1 – Nov 30, 2026", groupBy: "project", onchangeperiod });
  await vi.waitFor(() => expect(getByText("Salary due")).toBeInTheDocument());
  expect(getByRole("dialog", { name: "Export report" })).toBeInTheDocument();
  expect(within(getByRole("group", { name: "Format" })).getByRole("button", { name: "PDF" })).toHaveAttribute("aria-pressed", "true");
  expect(within(getByRole("group", { name: "Report" })).getByRole("button", { name: "Salary statement" })).toHaveAttribute("aria-pressed", "true");
  expect(getByText("tallyhour-salary-statement-2026-11-01_2026-11-30.pdf")).toHaveClass("mono");
  expect(getByText("To: Sam Lee")).toBeInTheDocument(); expect(getByText("Employee signature")).toBeInTheDocument();
  expect(getByRole("button", { name: "Download PDF" })).toBeEnabled();
});
it("switches to a text preview for CSV", async () => {
  api.preview.mockResolvedValue(ExportFixture.preview({ page: null, text: "Project,Entries,Hours,Decimal hours,Share\n", file_name: "x.csv" }));
  await user.click(getByRole("button", { name: "CSV" }));
  expect(await findByText(/Project,Entries,Hours,Decimal hours,Share/)).toBeInTheDocument();
  expect(getByRole("button", { name: "Download CSV" })).toBeInTheDocument();
});
it("the kind's own section is checked and locked; the groups label follows group-by", async () => {
  api.preview.mockResolvedValue(ExportFixture.preview({ locked: "groups" }));
  render(ExportDialog, { store, periodLabel: "…", groupBy: "tag", onchangeperiod });
  const groups = await findByRole("checkbox", { name: "Hours by tag" });
  expect(groups).toBeChecked(); expect(groups).toBeDisabled();
  await user.click(getByRole("checkbox", { name: "Every time entry" }));
  expect(api.preview).toHaveBeenLastCalledWith(expect.objectContaining({ options: expect.objectContaining({ entries: true }) }));
});
it("Change, Close and Download", async () => {
  await user.click(getByRole("button", { name: /Change/ })); expect(onchangeperiod).toHaveBeenCalled();
  await user.click(getByRole("button", { name: "Download PDF" })); expect(api.save).toHaveBeenCalled();
  await store.show(); await user.click(getAllByRole("button", { name: "Close" })[0]);
  expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
});

// PagePreview.test.ts
it("draws tables with widths, alignment, strong rows and the entry note", () => {
  const page = { ...ExportFixture.page(), tables: [{ title: null, header: true, columns: [{ header: "Date", right: false, width: 18 }, { header: "Duration", right: true, width: 14 }],
    rows: [{ cells: ["Nov 2", "8:00"], strong: false }, { cells: ["Total", "8:00"], strong: true }], note: "… and 3 more entries" }] };
  const { getByRole, getByText } = render(PagePreview, { page });
  expect(getByRole("columnheader", { name: "Date" }).style.width).toBe("18%");
  expect(getByRole("cell", { name: "Total" }).closest("tr")).toHaveClass("strong");
  expect(getByText("… and 3 more entries")).toBeInTheDocument();
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** `DialogHead`, `Dialog.flush`, `Checkbox.disabled` and the three components.
- [ ] **Step 4: Run, one at a time:** `ExportDialog.test.ts`, `PagePreview.test.ts`, `Dialog.test.ts`, `Toggles.test.ts`. Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): export dialog with format, report, options and live page preview"`

---

### Task 14: Wire Export into Reports and the dev mock

**Files:**
- Create: `ui/src/dev/MockExport.ts`
- Modify: `ui/src/components/RangePicker.svelte` (bindable `open`), `ui/src/screens/reports/{ReportsHeader,ReportsScreen}.svelte`, `ui/src/App.svelte`, `ui/src/dev/MockBackend.ts`
- Test: `ui/src/screens/reports/__tests__/ReportsScreen.test.ts`, `ui/src/dev/__tests__/MockBackend.test.ts`; reruns: `ui/src/components/__tests__/RangePicker.test.ts`, `ui/src/screens/reports/__tests__/ReportsHeader.test.ts`

**Interfaces:**
- Consumes: Tasks 12–13; plan 4 `ReportsScreen`, `MockReport.view`, `MockPeriods`.
- Produces:
  - `RangePicker` gains `open = $bindable(false)`. A fresh `RangeDraft` starts whenever `open` turns true (from the button or from outside); `draft` is cleared on close. Behavior is otherwise unchanged.
  - `ReportsHeader` gains `rangeOpen = $bindable(false)` and binds it to `RangePicker`'s `open`.
  - **`ReportsScreen`**: the props replace `onexport` with `exporter: ExportStore`.
    - Export → `exporter.show()`.
    - It renders `ExportDialog` with `periodLabel = $view?.period.label ?? ""` and `groupBy = $groupBy`.
    - `onchangeperiod`: `exporter.hide()`, `resumeExport = true`, `rangeOpen = true`.
    - An `$effect`: when `rangeOpen` turns false while `resumeExport`, `resumeExport = false` and `void exporter.show()`. Apply or cancel both return to the dialog, which shows the new period.
  - **`App.svelte`**: creates `const exporter = new ExportStore(new ExportService(), () => reportsStore.scope(), toasts)` and passes it to `ReportsScreen`. The `exportSoon` toast wiring is deleted.
  - **`MockExport`** (`dev/`, with the "sanctioned Rust-authoritative duplicate (ruling F12)" class comment), over `MockReport` and `MockPeriods`:
    - `preview(request): ExportPreview` gives:
      - the file name by the rule;
      - for PDF, a page built from `MockReport.view(...)` (statement rows from its KPIs, the group rows' hours and shares, at most 14 entry rows, the signature when the option is on);
      - for the other formats, a text: CSV groups (`Project,Entries,Hours,Decimal hours,Share` plus rows), JSON `{ "schema": 1, … }` pretty, or an XLSX sheet outline;
      - `locked` by kind.
    - `save(request): ExportSaved` = `{ file_name, path: "~/Downloads/" + file_name }`.
  - `MockBackend` registers `export_preview` and `export_file` (both read `args.request`).

- [ ] **Step 1: Write the failing tests.**

```ts
// ReportsScreen.test.ts — add FakeExportApi; props gain exporter
it("Export opens the dialog for the current scope", async () => {
  render(ReportsScreen, props);
  await findByText("Nov 1 – Nov 30, 2026");
  await user.click(getByRole("button", { name: "Export" }));
  expect(await findByRole("dialog", { name: "Export report" })).toBeInTheDocument();
  expect(exportApi.preview).toHaveBeenLastCalledWith(expect.objectContaining({ period: nov, group_by: "project" }));
});
it("Change opens the range picker and returns to the dialog with the new period", async () => {
  // open Export, click /Change/
  expect(queryByRole("dialog", { name: "Export report" })).toBeNull();
  expect(getByRole("dialog", { name: "Pick a period" })).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Last week" })); await user.click(getByRole("button", { name: "Apply" }));
  expect(await findByRole("dialog", { name: "Export report" })).toBeInTheDocument();
  expect(exportApi.preview).toHaveBeenLastCalledWith(expect.objectContaining({ period: { start: lastWeek.start, end: lastWeek.end } }));
});
it("cancelling the range picker also returns to the dialog", async () => { /* open Export, Change, Cancel -> "Export report" dialog shown again, period unchanged */ });

// MockBackend.test.ts
it("previews and saves exports", () => {
  const request = { period: nov, filter: EMPTY_FILTER, group_by: "project", format: "csv", kind: "summary", options: DEFAULT_EXPORT_OPTIONS };
  const csv = b.handle("export_preview", { request }) as ExportPreview;
  expect(csv.file_name).toBe("tallyhour-summary-2026-11-01_2026-11-30.csv");
  expect(csv.text!.startsWith("Project,Entries,Hours,Decimal hours,Share\n")).toBe(true);
  expect(csv.locked).toBe("groups");
  const pdf = b.handle("export_preview", { request: { ...request, format: "pdf", kind: "salary" } }) as ExportPreview;
  expect(pdf.page!.title).toBe("Salary statement"); expect(pdf.page!.signature).toEqual(["Employee signature", "Manager approval"]);
  expect((b.handle("export_file", { request }) as ExportSaved).file_name).toBe(csv.file_name);
});
```

  The cancel test's body must be written out as real assertions (ruling F11 of plan 4).
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the bindable `open`, the header and screen wiring, `App`, `MockExport` and the `MockBackend` entries.
- [ ] **Step 4: Run, one at a time:** `ReportsScreen.test.ts`, `MockBackend.test.ts`, `RangePicker.test.ts`, `ReportsHeader.test.ts`. Then `pnpm check`. Expected: PASS and clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): export dialog wired into Reports; change period round trip; mock exports"`

---

### Task 15: Visual check, sample files and final checks

**Files:**
- Modify: only what the checks show is off, in Tasks 8 and 13–14 files.
- Create: `.superpowers/sdd/2026-12-13-tallyhour-05-exports/` (screenshots and sample files; git-ignored).

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|MockExport" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900, dark theme, go to Reports, and click Export.
  3. Compare against the mockup's Export dialog (`docs/mockup/app.dc.html` in a second page; click its Export):
     - 1000px card with two panes, 20px title, label spacing, segment buttons, full-width Period button with the accent `Change`;
     - 13px option rows with the app checkbox; the 12px file line; `Download PDF` flex and `Close`;
     - the white page: shadow, Space Grotesk title, the `.pt` tables at 10px, the signature rules, the 9px footer;
     - the `<pre>` preview for CSV, JSON and Excel.
  4. Fix deviations and re-run the affected component tests, one file at a time.
  5. Save:
     - `export-pdf-dark.png`, `export-summary-locked-dark.png` (Summary: groups checkbox locked), `export-csv-dark.png`, `export-json-dark.png`, `export-xlsx-dark.png`;
     - `export-change-period-dark.png` (range picker opened from Change), `export-back-dark.png` (the dialog again with the applied period);
     - `export-pdf-light.png`.
  6. `list_network_requests`: nothing leaves `localhost`. Stop the dev server.
- [ ] **Step 3: Check the real files.**
  1. `TALLYHOUR_SAMPLES_DIR=$PWD/.superpowers/sdd/2026-12-13-tallyhour-05-exports cargo test -p tallyhour-export --test samples -- --ignored --test-threads=1`.
  2. Open `file://…/salary.pdf` in chrome-devtools and save `sample-pdf.png`. Compare with `export-pdf-dark.png`: same sections, order and figures ($2,703.10, +5:45, 54.5 %). Text must be selectable: `evaluate_script` with `window.getSelection` after a select-all, or `take_snapshot` showing the text layer.
  3. `unzip -l summary.xlsx` lists three worksheets. `head -3 detailed.csv` and `head -5 salary.json` match the tests' expectations.
  4. Fix and rerun the matching writer test if anything is off.
- [ ] **Step 4: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 5: Commit** the fixes, if any: `git add -A && git commit -m "fix: export visual and file fixes"`.
- [ ] **Owner check (deferred to the end-of-run summary, as ruling R1 of plan 2):** `TALLYHOUR_DATA_DIR=$(mktemp -d) pnpm tauri dev`:
  - add a few entries in last month, open Reports, Export;
  - save a PDF through the native dialog (default name shown; cancel once first: no toast), then an Excel file;
  - open both in the system viewer and LibreOffice.

---

## Self-review

1. **Spec coverage:**
   - 6.3 (crate takes a core report plus options, writes bytes, no database, one writer per format): Tasks 2–9.
   - 7.3 (working, settings used, filters): Task 3, with JSON in Task 6 and the preview in Task 10.
   - 9:
     - dialog with format, report, options and live preview: Tasks 12–14;
     - uses the Reports period and filters: Tasks 10, 12, 14;
     - save dialog and default name: Tasks 2, 11, 12;
     - PDF A4 with embedded font, the mockup's sections and no browser: Tasks 8, 9;
     - Excel with sheets, numeric cells, `H:MM` and decimal: Task 7;
     - CSV UTF-8 with the mockup header: Task 5;
     - JSON pretty, `schema: 1`, period, settings, totals, pay, groups, entries: Task 6.
   - 11 (export structure tests: CSV headers, JSON schema, XLSX sheet names, PDF produced): Tasks 5–9. 16 (PDF library choice): the header.
   - Mockup "Change" on the period: Task 14. "Uses the filters set in Reports": Task 13.
2. **Step scan:**
   - Every code step names its files and signatures. Copy is fixed in Global Constraints.
   - Test values are computed:
     - 4930/60 = 82.17 and 4115/60 = 68.58;
     - 4930/9045 = 54.5 % and 4115/9045 = 45.5 %;
     - 345 min → `+5:45` and $103.10;
     - 6000 min at 20,000 IRT → 2,000,000 IRT and `−45:00`;
     - Nov 2 08:00 + 4115 min ends at 20:35; Nov 9 08:00 + 4930 min ends at 18:10;
     - weekly columns for November 2026 (starting Sunday the 1st): `Nov 1`, `Nov 2–8` … `Nov 30`.
   - One comment-only test body (Task 14 cancel) is marked to be written out.
3. **Type consistency:**
   - `ExportFormat`, `ReportKind`, `ExportOptions` and `ExportOptionKey` are defined once in the export crate (Task 2). They are used by `ExportRequest` (Task 10) and TS (Tasks 11–14).
   - `StatementInput` (Task 2) feeds `DocumentBuilder` (3–4), `JsonWriter` (6), `Exporter` and `TextPreview` (9), and `ExportService` (10).
   - `Section::printed` (3) feeds the PDF layout (8) and the preview mapper (10).
   - `ReportScope` (12) is what `ReportsStore.scope` returns and what `ExportStore` and `App` pass on (14).
4. **Review Focus:**
   - item 1: Tasks 3, 5, 6, 7, 9;
   - item 2: Task 8;
   - item 3: Tasks 5, 7;
   - item 4: Tasks 8, 9;
   - item 5: Tasks 10, 12.
5. **Proportion:** code blocks are test assertions, the document types (Task 3) and one interface. Bodies are left to the implementer.
