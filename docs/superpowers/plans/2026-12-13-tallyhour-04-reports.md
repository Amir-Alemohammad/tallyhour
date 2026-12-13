# Tallyhour Plan 4: Reports — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Reports placeholder with the working Reports screen: the period range picker with presets and ‹ ›, the Summary / Detailed / Weekly tabs, filters with hours per option, group by, the four KPI tiles (with the spec 7.6 Required-tile override "Edit"), the hours chart, the split list and group table, Detailed paging and the Weekly matrix. Settings' salary preview starts using the Reports period.

**Architecture:**
- Rust builds the whole screen model. One command, `get_report(query)`, runs `ReportBuilder::try_build` and returns a `ReportView` in which every number is already text (durations, money, percentages, bar heights). The UI does no pay or duration math. Presets and ‹ › shifting are resolved by core (`PeriodPresets`, `Period::shift`) through two small commands.
- `src-tauri` gets a `ReportSource` (loads settings, required hours, entries, projects and tags for a period; `SalaryPreviewService` moves onto it), a `ReportService`, a `PeriodService`, and one view mapper per screen section (KPIs, required note, chart, groups, weekly, detail, filter options).
- The UI gets a `ReportPeriodStore` (shared with Settings' preview), a `ReportsStore` (tab, filter, group by, detail paging, latest-response-wins loading), a `RangePicker` built on a `MonthGrid` extracted from `DatePicker`, and one component per screen section. The Detailed tab's edit and delete reuse the tracker's `EntryDialog` and `TrackerStore`. The dev mock backend learns the three new commands.

**Tech Stack:** as plans 2–3 (Rust 1.98.1, Tauri 2.13.1, ts-rs 12, Svelte 5.61 runes, Vite 8, Vitest 5 + Testing Library). No new dependencies. No chart library: the chart is CSS bars, as in the mockup.

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 5, 6.6 (`RangePicker`), 7.2, 7.3, 7.4, 7.6 (second bullet) and 8 apply. Visual source of truth: `docs/mockup/app.dc.html` (`REPORTS` block; logic in `reportVals()`, `reportPickers()`, `rangeVals()`, `presetDefs()`, `shiftRange()`, `pickDay()`, `chart()`, `weekly()`, `groupRows()`, `kpiDur()`, `kpiMoney()`), reference screenshot `docs/images/preview-reports-dark.png`.

**Plan series:** plan 4 of 9. Out of scope here:
- The Export dialog and the writers: plan 5. The `Export` button is drawn as in the mockup; until plan 5 it shows the toast `Export comes in the next version.` (App passes the handler; plan 5 replaces it).
- Calendar: plan 6.

## Global Constraints

- **All plan 1–3 Global Constraints still apply** (toolchain 1.98.1, exact pins, no floating point for money or durations in Rust, entry minutes rounded half up, an entry belongs to the local date it starts on, no native `<select>`/date/time controls, Svelte 5 runes, callback props `on<event>`, stores expose `Readable`s, snake_case command arguments, ts-rs export with `TS_RS_LARGE_INT = "number"`, generated files committed and never hand-edited).
- **Memory-limited machine** (hard rule):
  - Rust: one test file per command, `cargo test -p <crate> --test <file> -- --test-threads=1`. `.cargo/config.toml` keeps `jobs = 2`.
  - UI, from the repo root: `npx vitest run --config ui/vite.config.ts <one-test-file> --no-file-parallelism`.
  - Never a whole suite; CI runs the suites. Run `free -m` before the first Tauri compile of a session and stop under 3 GB available.
- **Clean code** (hard rule): one responsibility per file; Rust types in `types/`, constants in `constants/`, logic in `impl` blocks (no free functions, test helpers go in `tests/support/mod.rs`); TypeScript types in `types/`, constants in `constants/`, helpers as class methods; no duplicated logic.
- **Rust is the authority for every displayed figure.** The UI never adds minutes, computes a percentage, a money amount or a bar height. Only the dev mock duplicates the rules (ruling F12, with the class comment).
- **Pay rules (spec 5, 7.3):** salary follows the filters, required time never does; a period is settled once, never month by month; the group table's Value = group minutes × the effective rate, no overtime multiplier; the table's total Value = worked minutes × the effective rate (`Report.worked_value`).
- **Durations:** KPI tiles read `150h 45m` (minutes hidden when `00`, hours grouped `1,234h`); tables, chart, tips and the Detailed/Weekly tabs keep `H:MM`.
- **Percentages:** shares and bar heights one decimal, half away from zero (`45.5%`); the Worked tile's "of required" a whole number.
- **Default period:** last month, every app start (not persisted; spec 8). Within a session the period, tab, filters and group-by survive leaving and re-entering Reports.
- **Copy** (exact; mockup unless marked *plan*):
  - Header: `Reports`; tabs `Summary` / `Detailed` / `Weekly` (Segmented, aria *plan* `Report type`); arias `Previous period` / `Next period`; `Export`; *plan* toast `Export comes in the next version.`
  - Range picker: popover aria `Pick a period`; presets `Today`, `Yesterday`, `This week`, `Last week`, `This month`, `Last month`, `Last 30 days`, `This year`, `Last year`, then `Custom range`; `From`, `To` (dates as `Nov 1, 2026`, an open end `—`); arias `Previous month` / `Next month`; weekday headers `Mo`…`Su`; hint `Now click the end date` / `1 day selected` / `{n} days selected`; `Cancel`, `Apply`.
  - Filters: arias `Filter by project`, `Filter by tag`, `Filter by billable`, `Group by`; `All projects` (meta = all hours), `All tags`; billable `Billable and not` (short `Any billing`), `Billable only` (`Billable`), `Non-billable only` (`Non-billable`); group prefix `Group by`, options `Project`, `Tag`, `Day`, `Description`; `Clear filters`.
  - KPI tiles: `Worked` with note `{n} entries · {p}% of required` (`1 entry`; *plan*: just `{n} entries` when required is 0); `Required` with note (spec 7.6) `{h}h · default` / `{h}h · set for this month` plus `Edit` for a whole single month, otherwise `{h} h a month, spread over working days`, *plan* `Months differ; spread over working days` when the touched months differ; `Extra hours` / `Missing hours` with notes `Paid at {factor}` (*plan* `Not paid` when overtime is unpaid), `Deducted from salary`, `Not deducted`; `Salary for this period` with note `Monthly salary, overtime at {factor}` (*plan* `Monthly salary, overtime not paid`) or `Hourly rate × hours`. Signs `+` and `−` (U+2212).
  - Required override editor (*plan*): Edit aria `Edit required hours for {Nov 2026}`, field label `Required hours for {Nov 2026}` (hidden label), `Save`, `Cancel`, `Use default` (only when the month has an override).
  - Empty: `No time entries match this period and these filters.`
  - Chart: `Hours per day` / `Hours per month`; `dashed line = target {H:MM}`; bar tip `{label}: {H:MM}`.
  - Summary: split title `By project` / `By tag` / `By day` / `By description` (top 6); table columns `{Project|Tag|Day|Description}` 40%, `Entries` 20%, `Hours` 13% right, `Share` 11% right, `Value` 16% right; sub `{n} entries` / `1 entry` / `{project} · {n} entries`; footer `Total`, worked, `100%`, total value; footnote `Value = hours × effective hourly rate ({rate}/h). Salary also counts overtime at the overtime rate, from Settings › Pay.`
  - Detailed: columns `Date` 12%, `Description` 26%, `Project` 19%, `Tags` 11%, `Time` 13%, `Duration` 8% right, `Actions` 11% right; `(no description)` muted; arias `Edit entry`, `Delete entry`; footer `{n} entries`, `Total`, worked; `Show 50 more`.
  - Weekly: `{Group}` 26%, one column per week (`Nov 2–8`, `Nov 30–Dec 6`), `Total` 11%; zero cells `0:00` muted; footer `Total`, totals, worked in accent.
  - Settings preview footnote (mockup): `Uses the period picked in Reports.`
  - *plan* period refusal: `Pick a valid period`.

## Review Focus

1. **Fast clicking on ‹ › or the filters:** responses can arrive out of order; the screen must show the report for the *last* request, never an older one that resolved late. Test in Task 8.
2. **An active filter whose project/tag has no hours in the new period** (after ‹ › or a different preset, or an archived project): the picker must keep showing that project as selected and highlighted, not fall back to `All projects` while the filter still applies. Rust keeps the active option in the list (Task 5); the picker label test is in Task 10.
3. **Entries near midnight in a non-UTC zone:** an entry at 21:00 UTC on Oct 31 belongs to Nov 1 in UTC+3:30 and counts in November's report and chart; one at 21:00 UTC on Nov 30 does not. Test in Task 5.
4. **A period with no required time** (Today on a Saturday, or a month overridden to 0): no panic or division by zero; Required `0h`, Worked note without a percentage, progress 0, the whole worked time as Extra hours. Test in Task 3.
5. **Long periods** (This year, Last year, a custom 13 months): the chart switches to monthly buckets titled `Hours per month`, the weekly matrix has one column per week (53 for 2026) and scrolls sideways. Tests in Tasks 4 and 5.

---

## File structure

```
crates/tallyhour-core/
  src/types/report.rs            GroupBy TS derive; Report.worked_value
  src/types/period.rs            PresetKind TS derive; Period::single_month
  src/types/currency.rs          Currency::symbol, symbol_after
  src/required.rs                RequiredHours::has_override
  src/money.rs                   MoneyFormat::number (format built on it), group_thousands pub
  src/report/builder.rs          worked_value
  tests/required.rs  tests/report_builder.rs  tests/money.rs  tests/period.rs
src-tauri/src/
  constants/mod.rs               report copy, PRESET_LABELS, DETAIL_PAGE_SIZE, CHART_MAX_TICKS
  types/period_input.rs  period_view.rs  preset_view.rs  report_filter_input.rs  report_query.rs
  types/kpi_figures.rs  required_note.rs  report_kpis.rs  chart_view.rs  group_view.rs
  types/detail_page.rs  weekly_view.rs  filter_options.rs  report_view.rs
  services/report_query_parser.rs  report_source.rs  period_service.rs  report_service.rs
  services/salary_preview_service.rs        (onto ReportSource)
  views/display_text.rs  period_view_mapper.rs  kpi_mapper.rs  required_note_mapper.rs
  views/group_colors.rs  chart_mapper.rs  group_mapper.rs  weekly_mapper.rs
  views/detail_mapper.rs  filter_options_builder.rs  report_view_mapper.rs
  views/salary_preview_mapper.rs            (onto DisplayText)
  commands/reports.rs  commands/salary.rs (period argument)  app/command_registry.rs (+3)
src-tauri/tests/
  period_service.rs  report_kpis.rs  report_sections.rs  report_service.rs  ipc.rs  salary_preview.rs  support/mod.rs
ui/src/
  types/generated/*.ts           new ts-rs output
  types/api.ts (+ ReportsApi)  types/reports.ts  types/calendar.ts (+ CellMark)
  constants/commands.ts  reports.ts  icons.ts  messages.ts  settings.ts
  services/ReportsService.ts  SettingsService.ts  RangeDraft.ts  DateText.ts (+ full)
  services/ReportPickerItems.ts  KpiParts.ts  ReportsCopy.ts
  stores/ReportPeriodStore.ts  ReportsStore.ts  SettingsStore.ts  MonthOverrideStore.ts  TrackerStore.ts
  components/MonthGrid.svelte  RangePicker.svelte  DatePicker.svelte  Picker.svelte (+ icon)
  components/Popover.svelte (+ align)  Kpi.svelte (parts)  ProgressBar.svelte (+ warn)
  styles/controls.css            shared .t table style
  screens/reports/ReportsScreen.svelte  ReportsHeader.svelte  ReportFilters.svelte  KpiTiles.svelte
  screens/reports/RequiredTile.svelte  SummaryTab.svelte  HoursChart.svelte  SplitList.svelte
  screens/reports/GroupTable.svelte  DetailTab.svelte  WeeklyTab.svelte
  screens/tracker/EntryEditor.svelte  TrackerScreen.svelte (uses it)
  screens/projects/ProjectsTable.svelte  (onto .t)   screens/settings/MonthOverrides.svelte
  layout/AppShell.svelte (+ reports snippet)  App.svelte
  dev/MockPeriods.ts  MockReportRows.ts  MockReportSections.ts  MockReport.ts  MockPay.ts  MockBackend.ts  MockSeed.ts
  test/ReportFixture.ts          shared ReportView builder for UI tests
  **/__tests__/*.test.ts, stores/__tests__/support/FakeReportsApi.ts
.superpowers/sdd/2026-12-13-tallyhour-04-reports/*.png   screenshots (Task 15)
```

**Plan-3 deferred minors folded in:**
- the salary preview fixed to last month and its `Uses last month.` footnote (Tasks 6, 7);
- `MonthOverrideStore.clearError` clearing a row's error from the add row's Cancel (Task 7);
- `SalaryPreviewMapper`'s private `hm_rounded` (moved to the shared `DisplayText`, Task 3);
- the mock test's `pricedBackend` deleting ids `1..500` (a magic number tied to the seed size), now that the seed grows (Task 14);
- `ipc.rs` import grouping (Task 6).

---

### Task 1: Core additions for the report view

**Files:**
- Modify: `crates/tallyhour-core/src/types/{report,period,currency}.rs`, `src/required.rs`, `src/money.rs`, `src/report/builder.rs`
- Test: `crates/tallyhour-core/tests/{required,report_builder,money,period}.rs`

**Interfaces:**
- Produces:
  - `GroupBy` and `PresetKind` gain `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]` (same as `Currency`). TS: `"project" | "tag" | "day" | "description"` and `"today" | "yesterday" | "thisWeek" | "lastWeek" | "thisMonth" | "lastMonth" | "last30Days" | "thisYear" | "lastYear"`.
  - `Report.worked_value: Decimal` = `PayCalculator::try_value_with(settings, &basis, worked_minutes)` (the group table's total Value).
  - `RequiredHours::has_override(&self, ym: YearMonth) -> bool` (true even when the override equals the default).
  - `Period::single_month(&self) -> Option<YearMonth>`: `Some` only when the period is exactly one whole calendar month. `shift`'s private `is_whole_months` stays.
  - `Currency::symbol(&self) -> &'static str` (`"$"`, `"€"`, `"IRT"`) and `Currency::symbol_after(&self) -> bool` (true for IRT only).
  - `MoneyFormat::number(amount: Decimal, currency: Currency) -> String`: rounded, grouped, signed digits without the symbol (`"2,703.10"`, `"-5.00"`, `"2,703"`). `format` is rebuilt on `number` + `symbol` with identical output; `group_thousands` becomes `pub`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/required.rs
#[test]
fn has_override_is_true_for_set_months_even_at_the_default() {
    let r = RequiredHours::new(145, BTreeMap::from([(ym(2026, 11), 145), (ym(2026, 12), 0)]));
    assert!(r.has_override(ym(2026, 11)));
    assert!(r.has_override(ym(2026, 12)));
    assert!(!r.has_override(ym(2026, 10)));
}

// tests/period.rs
#[test]
fn single_month_only_for_one_whole_month() {
    assert_eq!(Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap().single_month(), Some(ym(2026, 11)));
    assert_eq!(Period::new(d(2026, 11, 2), d(2026, 11, 30)).unwrap().single_month(), None);
    assert_eq!(Period::new(d(2026, 10, 1), d(2026, 11, 30)).unwrap().single_month(), None);
    assert_eq!(Period::new(d(2026, 2, 1), d(2026, 2, 28)).unwrap().single_month(), Some(ym(2026, 2)));
}

// tests/money.rs
#[test]
fn number_is_the_formatted_amount_without_symbol() {
    assert_eq!(MoneyFormat::number(dec!(2703.1034), Currency::Usd), "2,703.10");
    assert_eq!(MoneyFormat::number(dec!(2703.5), Currency::Irt), "2,704");
    assert_eq!(MoneyFormat::number(dec!(-5), Currency::Eur), "-5.00");
    assert_eq!((Currency::Usd.symbol(), Currency::Irt.symbol(), Currency::Irt.symbol_after()), ("$", "IRT", true));
}

// tests/report_builder.rs
#[test]
fn worked_value_is_worked_minutes_at_the_exact_rate() {
    let r = ReportBuilder::build(&fixture(november_entries(), ReportFilter::default()).input());
    assert_eq!(r.worked_value, dec!(2703.10)); // 9045 min × 2600 / 8700
}
```

  `ym(y, m)` is added to `tests/support/mod.rs` if not already there.
- [ ] **Step 2: Run them, one file at a time.** `cargo test -p tallyhour-core --test required -- --test-threads=1`, then `--test period`, `--test money`, `--test report_builder`. Expected: compile errors.
- [ ] **Step 3: Implement** the derives and the five additions. `MoneyFormat::format` keeps every existing `money.rs` assertion green.
- [ ] **Step 4: Run the four files again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(core): worked value, single month, override check, money number, TS for GroupBy and PresetKind"`

---

### Task 2: Period plumbing and the shared report source

**Files:**
- Create: `src-tauri/src/types/{period_input,period_view,preset_view}.rs`, `src-tauri/src/services/{report_query_parser,report_source,period_service}.rs`, `src-tauri/src/views/period_view_mapper.rs`
- Modify: `src-tauri/src/services/{mod,salary_preview_service}.rs`, `src-tauri/src/views/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/period_service.rs`, `src-tauri/tests/salary_preview.rs` (rerun)

**Interfaces:**
- Consumes: core `PeriodPresets::{all, resolve}`, `Period::{new, shift, label}`, `DATE_FORMAT`, `DATE_TEXT_LEN`.
- Produces:
  - **Types** (all `Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS, #[ts(export)]`):
    - `PeriodInput { start: String, end: String }` (`YYYY-MM-DD`);
    - `PeriodView { start: String, end: String, label: String }`;
    - `PresetView { kind: PresetKind, label: String, period: PeriodView }`.
  - **`ReportQueryParser::period(input: &PeriodInput) -> Result<Period, AppError>`**: each date exactly `DATE_TEXT_LEN` characters parsed with `DATE_FORMAT`, then `Period::new`; any failure → `InvalidInput(INVALID_PERIOD)` with `INVALID_PERIOD = "Pick a valid period"`.
  - **`PeriodViewMapper::view(period: &Period) -> PeriodView`** (dates as `%Y-%m-%d`, `label = period.label()`).
  - **`PeriodService`** (no state):
    - `presets(today: NaiveDate) -> Vec<PresetView>` in `PeriodPresets::all()` order, labels from `PRESET_LABELS: [&str; 9]` (`Today`, `Yesterday`, `This week`, `Last week`, `This month`, `Last month`, `Last 30 days`, `This year`, `Last year`);
    - `shift(input: &PeriodInput, direction: i32) -> Result<PeriodView, AppError>` uses `direction.signum()` (0 returns the period unchanged).
  - **`ReportSource`** (`services/report_source.rs`): `pub settings: Settings, pub required: RequiredHours, pub entries: Vec<TimeEntry>, pub projects: Vec<Project>, pub tags: Vec<Tag>`;
    - `load(db: &Database, zone: &dyn LocalZone, period: &Period) -> Result<ReportSource, AppError>` (stored settings; `MonthOverrideRepo::required_hours(settings.required_hours_default)`; `EntriesInPeriod::finished`; `ProjectRepo::list(true)`; `TagRepo::list`);
    - `build(&self, period: Period, filter: ReportFilter, group_by: GroupBy, zone: &dyn LocalZone) -> Result<Report, AppError>` (`ReportBuilder::try_build`).
  - `SalaryPreviewService::preview` is rewritten on `ReportSource` (no behavior change).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/period_service.rs
#[test]
fn presets_resolve_against_today_in_picker_order() {
    let presets = PeriodService::presets(d(2026, 12, 13));
    let labels: Vec<&str> = presets.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(labels, ["Today", "Yesterday", "This week", "Last week", "This month", "Last month", "Last 30 days", "This year", "Last year"]);
    let last_month = &presets[5];
    assert_eq!(last_month.kind, PresetKind::LastMonth);
    assert_eq!((last_month.period.start.as_str(), last_month.period.end.as_str()), ("2026-11-01", "2026-11-30"));
    assert_eq!(last_month.period.label, "Nov 1 – Nov 30, 2026");
    assert_eq!((presets[2].period.start.as_str(), presets[2].period.end.as_str()), ("2026-12-07", "2026-12-13"));
    assert_eq!(presets[6].period.start, "2026-11-14");
}
#[test]
fn shift_moves_months_by_months_and_days_by_length() {
    let nov = period_input("2026-11-01", "2026-11-30");
    assert_eq!(PeriodService::shift(&nov, -1).unwrap().label, "Oct 1 – Oct 31, 2026");
    let week = PeriodService::shift(&period_input("2026-12-07", "2026-12-13"), 1).unwrap();
    assert_eq!((week.start.as_str(), week.end.as_str()), ("2026-12-14", "2026-12-20"));
    let two = PeriodService::shift(&period_input("2026-10-01", "2026-11-30"), 5).unwrap(); // signum
    assert_eq!(two.label, "Dec 1, 2026 – Jan 31, 2027");
}
#[test]
fn bad_periods_are_refused_with_user_copy() {
    for (start, end) in [("2026-11-30", "2026-11-01"), ("2026-1-1", "2026-01-31"), ("", "2026-01-31")] {
        assert_eq!(ReportQueryParser::period(&period_input(start, end)).unwrap_err(), AppError::InvalidInput("Pick a valid period".into()));
    }
}
```

  `support::period_input(start, end) -> PeriodInput` is added to `tests/support/mod.rs`.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test period_service -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, parser, mapper, `PeriodService` and `ReportSource`; move `SalaryPreviewService` onto `ReportSource`.
- [ ] **Step 4: Run `--test period_service`, then `--test salary_preview`.** Expected: PASS (the preview is unchanged).
- [ ] **Step 5: Commit.** `git commit -m "feat(app): period presets and shifting, shared report source"`

---

### Task 3: KPI tiles and the required-hours note

**Files:**
- Create: `src-tauri/src/types/{kpi_figures,required_note,report_kpis}.rs`, `src-tauri/src/views/{display_text,kpi_mapper,required_note_mapper}.rs`
- Modify: `src-tauri/src/views/{mod,salary_preview_mapper}.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/constants/mod.rs`, `src-tauri/tests/support/mod.rs`
- Test: `src-tauri/tests/report_kpis.rs`, `src-tauri/tests/salary_preview.rs` (rerun)

**Interfaces:**
- Consumes: Task 1 `Period::single_month`, `RequiredHours::{has_override, month_hours, default_hours}`, `MoneyFormat::{number, group_thousands}`, `Currency::{symbol, symbol_after}`; core `PayLabels::overtime_factor`, `DateLabels::month_year`, `DurationFormat::hm`.
- Produces:
  - **Types** (TS export):
    - `DurationKpi { sign: String, hours: String, minutes: Option<String> }` — `hours` grouped (`"1,234"`), `minutes` two digits or `None` when `00`;
    - `MoneyKpi { prefix: String, amount: String, suffix: String }`;
    - `StatusTone` enum `Ok | Warn | Danger`, `#[serde(rename_all = "lowercase")]`;
    - `RequiredNote { text: String, month: Option<String>, month_label: Option<String>, hours: u32, overridden: bool }` — `month` is `YYYY-MM`, set only for a whole single month;
    - `ReportKpis { worked: DurationKpi, worked_note: String, progress_percent: u32, met: bool, required: DurationKpi, required_note: RequiredNote, difference_label: String, difference: DurationKpi, difference_tone: StatusTone, difference_note: String, salary: MoneyKpi, salary_note: String }`.
  - **`DisplayText`** (`views/display_text.rs`, the one place numbers become text for reports):
    - `whole_minutes(minutes: Decimal) -> i64` (half away from zero);
    - `hm_rounded(minutes: Decimal) -> String` (`SalaryPreviewMapper` drops its private copy and uses this);
    - `percent(part: Decimal, whole: Decimal) -> String` — one decimal without `%` (`"45.5"`), `"0.0"` when `whole` is 0;
    - `entries(count: usize) -> String` (`"1 entry"`, `"71 entries"`).
  - **`RequiredNoteMapper::note(period: &Period, required: &RequiredHours) -> RequiredNote`** (copy in Global Constraints): whole single month → `{h}h · default` / `{h}h · set for this month`, `month`/`month_label` set; otherwise all touched months with equal hours → `{h} h a month, spread over working days`; else `Months differ; spread over working days` with `hours = default_hours`.
  - **`KpiMapper`**:
    - `duration(minutes: Decimal, sign: &str) -> DurationKpi` (uses the absolute value);
    - `money(amount: Decimal, currency: Currency) -> MoneyKpi`;
    - `kpis(report: &Report, settings: &Settings, note: RequiredNote) -> ReportKpis`:
      - worked = `report.worked_minutes`; percent = worked × 100 / required, whole, half away from zero; `worked_note` = `{entries} · {p}% of required` (just `{entries}` when required is 0); `progress_percent` = `min(100, p)` (0 when required is 0); `met` = worked ≥ required;
      - difference = `pay.difference_minutes`: ≥ 0 → `Extra hours`, sign `+`, `Warn`, note `Paid at {factor}` (`Not paid` for `Overtime::Unpaid`); < 0 → `Missing hours`, sign `−`, `Danger`, note `Deducted from salary` (monthly with deduct on) or `Not deducted`;
      - salary = `pay.total`; note `Monthly salary, overtime at {factor}` / `Monthly salary, overtime not paid` / `Hourly rate × hours`.
  - `support::november_report(settings: &Settings, required: &RequiredHours, period: Period, minutes: i64) -> Report`: one unassigned entry of `minutes` at `utc(2026, 11, 2, 8, 0)` (or the period's first day at 08:00 when the period does not contain Nov 2), zone `FixedOffsetZone::new(0)`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/report_kpis.rs — monthly 2600, 145 h default, 1×, deduct on (Settings::default + amount)
#[test]
fn spec_example_tiles() {
    let k = kpis(&monthly(), november(), 9045);
    assert_eq!(k.worked, DurationKpi { sign: "".into(), hours: "150".into(), minutes: Some("45".into()) });
    assert_eq!((k.worked_note.as_str(), k.progress_percent, k.met), ("1 entry · 104% of required", 100, true));
    assert_eq!(k.required, DurationKpi { sign: "".into(), hours: "145".into(), minutes: None });
    assert_eq!((k.difference_label.as_str(), k.difference_tone, k.difference_note.as_str()), ("Extra hours", StatusTone::Warn, "Paid at 1×"));
    assert_eq!(k.difference, DurationKpi { sign: "+".into(), hours: "5".into(), minutes: Some("45".into()) });
    assert_eq!(k.salary, MoneyKpi { prefix: "$".into(), amount: "2,703.10".into(), suffix: "".into() });
    assert_eq!(k.salary_note, "Monthly salary, overtime at 1×");
}
#[test]
fn missing_hours_deducted_or_not() {
    let k = kpis(&monthly(), november(), 6000);
    assert_eq!((k.worked_note.as_str(), k.progress_percent, k.met), ("1 entry · 69% of required", 69, false));
    assert_eq!((k.difference_label.as_str(), k.difference.sign.as_str(), k.difference.hours.as_str()), ("Missing hours", "−", "45"));
    assert_eq!((k.difference_tone, k.difference_note.as_str(), k.salary.amount.as_str()), (StatusTone::Danger, "Deducted from salary", "1,793.10"));
    let fixed = kpis(&Settings { deduct_missing: false, ..monthly() }, november(), 6000);
    assert_eq!((fixed.difference_note.as_str(), fixed.salary.amount.as_str()), ("Not deducted", "2,600.00"));
    let hourly = kpis(&Settings { pay_mode: PayMode::Hourly, amount: dec!(20), ..Settings::default() }, november(), 6000);
    assert_eq!((hourly.difference_note.as_str(), hourly.salary_note.as_str(), hourly.salary.amount.as_str()), ("Not deducted", "Hourly rate × hours", "2,000.00"));
}
#[test]
fn irt_and_unpaid_overtime_notes() {
    let k = kpis(&Settings { currency: Currency::Irt, overtime: Overtime::Unpaid, ..monthly() }, november(), 9045);
    assert_eq!(k.salary, MoneyKpi { prefix: "".into(), amount: "2,600".into(), suffix: "IRT".into() });
    assert_eq!((k.difference_note.as_str(), k.salary_note.as_str()), ("Not paid", "Monthly salary, overtime not paid"));
}
#[test]
fn a_period_with_no_required_time() {
    let saturday = Period::new(d(2026, 11, 7), d(2026, 11, 7)).unwrap();
    let k = kpis(&monthly(), saturday, 120);
    assert_eq!((k.required.hours.as_str(), k.required.minutes.clone()), ("0", None));
    assert_eq!((k.worked_note.as_str(), k.progress_percent), ("1 entry", 0));
    assert_eq!((k.difference_label.as_str(), k.difference.hours.as_str()), ("Extra hours", "2"));
}
#[test]
fn large_hours_are_grouped() {
    assert_eq!(KpiMapper::duration(dec!(74045.6), "").hours, "1,234");
    assert_eq!(KpiMapper::duration(dec!(74045.6), "").minutes.as_deref(), Some("06"));
}
#[test]
fn required_note_for_months_and_other_periods() {
    let none = RequiredHours::new(145, BTreeMap::new());
    let nov = RequiredNoteMapper::note(&november(), &none);
    assert_eq!(nov, RequiredNote { text: "145h · default".into(), month: Some("2026-11".into()), month_label: Some("Nov 2026".into()), hours: 145, overridden: false });
    let set = RequiredHours::new(145, BTreeMap::from([(ym(2026, 11), 120)]));
    assert_eq!(RequiredNoteMapper::note(&november(), &set).text, "120h · set for this month");
    assert!(RequiredNoteMapper::note(&november(), &set).overridden);
    let week = Period::new(d(2026, 11, 2), d(2026, 11, 8)).unwrap();
    assert_eq!(RequiredNoteMapper::note(&week, &none).text, "145 h a month, spread over working days");
    assert_eq!(RequiredNoteMapper::note(&week, &none).month, None);
    let two = Period::new(d(2026, 10, 1), d(2026, 11, 30)).unwrap();
    assert_eq!(RequiredNoteMapper::note(&two, &set).text, "Months differ; spread over working days");
}
#[test]
fn display_text_rules() {
    assert_eq!((DisplayText::percent(dec!(4115), dec!(9045)), DisplayText::percent(dec!(1), dec!(0))), ("45.5".into(), "0.0".into()));
    assert_eq!((DisplayText::entries(1), DisplayText::entries(71)), ("1 entry".into(), "71 entries".into()));
    assert_eq!(DisplayText::hm_rounded(dec!(414.2857)), "6:54");
}
```

  `kpis(settings, period, minutes)` in the test = `KpiMapper::kpis(&report, settings, RequiredNoteMapper::note(...))` over `support::november_report` with `RequiredHours::new(145, BTreeMap::new())`; `monthly()` and `november()` also go in `support`.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test report_kpis -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, `DisplayText`, `RequiredNoteMapper`, `KpiMapper`; move `SalaryPreviewMapper` onto `DisplayText::hm_rounded`. Copy goes in `constants/mod.rs` under a `// Reports` heading.
- [ ] **Step 4: Run `--test report_kpis`, then `--test salary_preview`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): report KPI tiles and required-hours note"`

---

### Task 4: Chart, groups and weekly views

**Files:**
- Create: `src-tauri/src/types/{chart_view,group_view,weekly_view}.rs`, `src-tauri/src/views/{group_colors,chart_mapper,group_mapper,weekly_mapper}.rs`
- Modify: `src-tauri/src/views/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/report_sections.rs`

**Interfaces:**
- Consumes: core `ChartSeries`, `ChartBucket`, `Group`, `WeeklyMatrix`, `MoneyFormat::format`, `DurationFormat::hm`; Task 3 `DisplayText`, `StatusTone`; `PROJECT_PALETTE`.
- Produces:
  - **Types** (TS export):
    - `ChartBarView { label: String, tip: String, height_percent: String, tone: StatusTone }`; `ChartView { title: String, target: String, target_percent: String, bars: Vec<ChartBarView>, ticks: Vec<String> }`;
    - `GroupView { key: String, name: String, color: String, sub: String, hours: String, share: String, value: String }` (`share` with `%`);
    - `WeeklyCellView { text: String, empty: bool }`; `WeeklyRowView { key: String, name: String, color: String, cells: Vec<WeeklyCellView>, total: String }`; `WeeklyView { columns: Vec<String>, rows: Vec<WeeklyRowView>, totals: Vec<String>, total: String }`.
  - **`GroupColors::of(group: &Group, index: usize) -> String`**: the group's color, else `PROJECT_PALETTE[index % 8]` (mockup `groupRows`). Shared by groups and weekly rows.
  - **`ChartMapper::view(chart: &ChartSeries) -> ChartView`**:
    - title `Hours per day` when `daily`, else `Hours per month`; `target = DisplayText::hm_rounded(target_line_minutes)`; `target_percent = DisplayText::percent(target_line, max_minutes)`;
    - each bar: `height_percent = percent(minutes, max_minutes)`, `tone = Ok` when `met || weekend` else `Warn`, `tip = "{label}: {H:MM}"`;
    - ticks (mockup): `step = max(1, (n - 1) / 4)`, labels at `0, step, 2·step, …`, at most `CHART_MAX_TICKS = 5`.
  - **`GroupMapper::rows(groups: &[Group], values: &[Decimal], currency: Currency) -> Vec<GroupView>`**: `sub` = `{subtitle} · {entries}` when the group has a subtitle, else `{entries}`; `hours` H:MM; `share = "{percent(share, 1)}%"`; `value` = `MoneyFormat::format(values[i])`.
  - **`WeeklyMapper::view(matrix: &WeeklyMatrix) -> WeeklyView`**: `columns` = column labels; a cell is `H:MM` with `empty = minutes == 0`; row `total` = the group's minutes; `totals` and `total` H:MM.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/report_sections.rs
#[test]
fn daily_chart_bars_target_and_tones() {
    let chart = ChartSeries { daily: true, target_line_minutes: dec!(400), max_minutes: dec!(520), buckets: vec![
        bucket("Nov 2", 480, dec!(400), false), bucket("Nov 3", 200, dec!(400), false), bucket("Nov 7", 0, dec!(0), true)] };
    let v = ChartMapper::view(&chart);
    assert_eq!((v.title.as_str(), v.target.as_str(), v.target_percent.as_str()), ("Hours per day", "6:40", "76.9"));
    let heights: Vec<&str> = v.bars.iter().map(|b| b.height_percent.as_str()).collect();
    assert_eq!(heights, ["92.3", "38.5", "0.0"]);
    assert_eq!(v.bars.iter().map(|b| b.tone).collect::<Vec<_>>(), [StatusTone::Ok, StatusTone::Warn, StatusTone::Ok]);
    assert_eq!(v.bars[1].tip, "Nov 3: 3:20");
    assert_eq!(v.ticks, ["Nov 2", "Nov 3", "Nov 7"]);
}
#[test]
fn thirty_days_get_five_ticks_and_long_periods_are_monthly() {
    let days: Vec<ChartBucket> = (1..=30).map(|n| bucket(&format!("Nov {n}"), 0, dec!(0), false)).collect();
    let v = ChartMapper::view(&ChartSeries { daily: true, buckets: days, target_line_minutes: dec!(0), max_minutes: dec!(60) });
    assert_eq!(v.ticks, ["Nov 1", "Nov 8", "Nov 15", "Nov 22", "Nov 29"]);
    let months = ChartSeries { daily: false, buckets: vec![bucket("Jan 2026", 0, dec!(0), false)], target_line_minutes: dec!(8700), max_minutes: dec!(11310) };
    assert_eq!(ChartMapper::view(&months).title, "Hours per month");
}
#[test]
fn groups_carry_share_value_sub_and_palette_fallback() {
    let groups = vec![group("1", "Platform API", Some("#4C8DFF"), None, 4115, 27, dec!(4115) / dec!(9045)),
                      group("backend", "backend", None, None, 30, 1, dec!(30) / dec!(9045)),
                      group("Spec", "Spec", Some("#4C8DFF"), Some("Platform API"), 60, 3, dec!(60) / dec!(9045))];
    let rows = GroupMapper::rows(&groups, &[dec!(1229.77), dec!(8.97), dec!(17.93)], Currency::Usd);
    assert_eq!((rows[0].hours.as_str(), rows[0].share.as_str(), rows[0].value.as_str(), rows[0].sub.as_str()), ("68:35", "45.5%", "$1,229.77", "27 entries"));
    assert_eq!((rows[1].color.as_str(), rows[1].sub.as_str()), ("#F28C38", "1 entry"));
    assert_eq!(rows[2].sub, "Platform API · 3 entries");
}
#[test]
fn weekly_cells_totals_and_muted_zeros() {
    let matrix = WeeklyMatrix { columns: vec![column("Nov 2–8"), column("Nov 9–15")],
        rows: vec![WeeklyRow { group: group("1", "Platform API", Some("#4C8DFF"), None, 480, 2, dec!(1)), cells: vec![480, 0] }],
        totals: vec![480, 0], total: 480 };
    let v = WeeklyMapper::view(&matrix);
    assert_eq!(v.columns, ["Nov 2–8", "Nov 9–15"]);
    assert_eq!(v.rows[0].cells, [WeeklyCellView { text: "8:00".into(), empty: false }, WeeklyCellView { text: "0:00".into(), empty: true }]);
    assert_eq!((v.rows[0].total.as_str(), v.totals.clone(), v.total.as_str()), ("8:00", vec!["8:00".to_string(), "0:00".to_string()], "8:00"));
}
```

  `bucket`, `group` and `column` builders go in `tests/support/mod.rs` (`column` takes the label and fills `start`/`end` with any dates).
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test report_sections -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types and the four mappers.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): report chart, group and weekly views"`

---

### Task 5: Detail page, filter options and the report service

**Files:**
- Create: `src-tauri/src/types/{report_filter_input,report_query,detail_page,filter_options,report_view}.rs`, `src-tauri/src/views/{detail_mapper,filter_options_builder,report_view_mapper}.rs`, `src-tauri/src/services/report_service.rs`
- Modify: `src-tauri/src/services/{mod,report_query_parser}.rs`, `src-tauri/src/views/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/report_service.rs`

**Interfaces:**
- Consumes: Tasks 2–4; plan 2 `CatalogLookup::new`, `EntryViewMapper::new(&lookup, zone).map(&TimeEntry) -> EntryView`; core `ReportRows::build`.
- Produces:
  - **Types** (TS export):
    - `BillableChoice` enum `Any | Yes | No` (`lowercase`); `ReportFilterInput { project_id: Option<i64>, tag_id: Option<i64>, billable: BillableChoice }`;
    - `ReportQuery { period: PeriodInput, filter: ReportFilterInput, group_by: GroupBy, detail_limit: u32 }`;
    - `DetailRowView { entry: EntryView, date: String, description: String, description_muted: bool, tags: String, duration: String }`; `DetailPage { rows: Vec<DetailRowView>, total_count: u32, count_label: String, has_more: bool }`;
    - `FilterOption { id: i64, name: String, color: Option<String>, hours: String }`; `FilterOptions { all_hours: String, projects: Vec<FilterOption>, tags: Vec<FilterOption> }`;
    - `ReportView { period: PeriodView, entry_count: u32, empty: bool, kpis: ReportKpis, hourly_rate: String, chart: ChartView, groups: Vec<GroupView>, total_hours: String, total_value: String, detail: DetailPage, weekly: WeeklyView, options: FilterOptions }`.
  - **`ReportQueryParser`** gains `filter(input: &ReportFilterInput) -> ReportFilter` and `detail_limit(limit: u32) -> usize` (`max(limit, 1)`; the UI pages by `DETAIL_PAGE_SIZE = 50`).
  - **`DetailMapper::page(rows: &[ReportRow], entries: &HashMap<EntryId, &TimeEntry>, mapper: &EntryViewMapper, limit: usize) -> DetailPage`**: first `limit` rows in report order (newest first); `date = DateLabels::day`; empty description → `(no description)` with `description_muted`; `tags` joined with `", "`; `duration` = the row's **rounded** minutes as H:MM (the embedded `entry` keeps its own unrounded labels for the edit dialog); `count_label = DisplayText::entries(total)`; `has_more = total > limit`.
  - **`FilterOptionsBuilder::build(rows: &[ReportRow], projects: &[Project], tags: &[Tag], active: &ReportFilter) -> FilterOptions`** from the period's **unfiltered** rows: per-project and per-tag H:MM (`""` when 0); `all_hours` = all rows; projects in repo order, archived ones only with hours in the period **or when they are the active filter**; every tag.
  - **`ReportViewMapper::new(source: &ReportSource, zone: &dyn LocalZone)`**, `view(&self, report: &Report, options: FilterOptions, detail_limit: usize) -> ReportView` — assembles every mapper; `hourly_rate = MoneyFormat::format(pay.hourly_rate)`, `total_hours = H:MM(worked)`, `total_value = MoneyFormat::format(report.worked_value)`.
  - **`ReportService<'a>::new(db, zone)`**, `report(&self, query: &ReportQuery) -> Result<ReportView, AppError>`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/report_service.rs — zone FixedOffsetZone::new(210); monthly 2600 / 145
#[test]
fn november_matches_the_spec_example() {
    // one unassigned entry of 9045 min at utc(2026, 11, 2, 8, 0)
    let v = svc.report(&query("2026-11-01", "2026-11-30")).unwrap();
    assert_eq!((v.period.label.as_str(), v.entry_count, v.empty), ("Nov 1 – Nov 30, 2026", 1, false));
    assert_eq!((v.kpis.salary.amount.as_str(), v.hourly_rate.as_str()), ("2,703.10", "$17.93"));
    assert_eq!((v.total_hours.as_str(), v.total_value.as_str()), ("150:45", "$2,703.10"));
    assert_eq!((v.groups[0].name.as_str(), v.groups[0].share.as_str()), ("No project", "100.0%"));
    assert_eq!(v.kpis.required_note.text, "145h · default");
}
#[test]
fn filters_recalculate_worked_against_full_required() {
    // project "Platform API" entry 120 min, unassigned entry 60 min, both in November
    let v = svc.report(&ReportQuery { filter: only_project(platform), ..query("2026-11-01", "2026-11-30") }).unwrap();
    assert_eq!((v.kpis.worked.hours.as_str(), v.kpis.required.hours.as_str()), ("2", "145"));
    assert_eq!(v.kpis.difference_label, "Missing hours");
    assert_eq!(v.options.all_hours, "3:00"); // options ignore the filter
}
#[test]
fn detail_pages_newest_first_with_rounded_durations() {
    // rounding 15; entries Nov 2 (473 min, tags backend+team), Nov 3 (60), Nov 4 (60, empty description)
    let v = svc.report(&ReportQuery { detail_limit: 2, ..query("2026-11-01", "2026-11-30") }).unwrap();
    assert_eq!((v.detail.rows.len(), v.detail.total_count, v.detail.has_more, v.detail.count_label.as_str()), (2, 3, true, "3 entries"));
    assert_eq!((v.detail.rows[0].date.as_str(), v.detail.rows[0].description.as_str(), v.detail.rows[0].description_muted), ("Nov 4", "(no description)", true));
    let first = &v.detail.rows[1]; // Nov 3
    assert_eq!(first.date, "Nov 3");
    let full = svc.report(&query("2026-11-01", "2026-11-30")).unwrap();
    let nov2 = &full.detail.rows[2];
    assert_eq!((nov2.duration.as_str(), nov2.entry.duration_label.as_str(), nov2.tags.as_str()), ("8:00", "7:53", "backend, team"));
}
#[test]
fn options_show_period_hours_and_keep_the_active_filter() {
    // projects "Idle" (no entries), "Old" (archived, 60 min in Oct only), "Platform API" (120 min in Nov); tags backend (on the Nov entry), team
    let v = svc.report(&query("2026-11-01", "2026-11-30")).unwrap();
    let names: Vec<(&str, &str)> = v.options.projects.iter().map(|o| (o.name.as_str(), o.hours.as_str())).collect();
    assert_eq!(names, [("Idle", ""), ("Platform API", "2:00")]);
    assert_eq!(v.options.tags.iter().map(|o| (o.name.as_str(), o.hours.as_str())).collect::<Vec<_>>(), [("backend", "2:00"), ("team", "")]);
    let filtered = svc.report(&ReportQuery { filter: only_project(old), ..query("2026-11-01", "2026-11-30") }).unwrap();
    assert!(filtered.options.projects.iter().any(|o| o.name == "Old"));
    assert!(filtered.empty);
}
#[test]
fn local_dates_decide_the_period() {
    // 60 min at utc(2026, 10, 31, 21, 0) (Nov 1 local) and 60 min at utc(2026, 11, 30, 21, 0) (Dec 1 local)
    let v = svc.report(&query("2026-11-01", "2026-11-30")).unwrap();
    assert_eq!((v.entry_count, v.total_hours.as_str()), (1, "1:00"));
    assert_ne!(v.chart.bars[0].height_percent, "0.0"); // the Nov 1 bar
}
#[test]
fn a_year_is_monthly_in_the_chart_and_weekly_by_week() {
    let v = svc.report(&query("2026-01-01", "2026-12-31")).unwrap();
    assert_eq!((v.chart.title.as_str(), v.chart.bars.len(), v.weekly.columns.len()), ("Hours per month", 12, 53));
}
#[test]
fn a_bad_period_is_invalid_input() {
    assert_eq!(svc.report(&query("2026-11-30", "2026-11-01")).unwrap_err(), AppError::InvalidInput("Pick a valid period".into()));
}
```

  `support::query(start, end) -> ReportQuery` (no filter, group by project, `detail_limit` 50) and `support::only_project(id) -> ReportFilterInput` are added to `tests/support/mod.rs`.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test report_service -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, parser additions, `DetailMapper`, `FilterOptionsBuilder`, `ReportViewMapper` and `ReportService` (load `ReportSource` once; build the filtered report with `source.build`; build the unfiltered rows with `ReportRows::build` and `ReportFilter::default()` for the options).
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): report service with detail paging and filter options"`

---

### Task 6: Report commands and the salary preview period

**Files:**
- Create: `src-tauri/src/commands/reports.rs`
- Modify: `src-tauri/src/commands/{mod,salary}.rs`, `src-tauri/src/app/command_registry.rs`, `src-tauri/tests/ipc.rs` (also regroup its imports, plan-3 minor)
- Test: `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Tasks 2 and 5.
- Produces (`state.with_db` pattern; zone `SystemZone`; today `Now::system().today`):

| File | Command (args) → result |
|---|---|
| `reports.rs` | `get_report(query: ReportQuery)` → `ReportView`; `report_presets()` → `Vec<PresetView>`; `shift_period(period: PeriodInput, direction: i32)` → `PeriodView` |
| `salary.rs` | `salary_preview(period: Option<PeriodInput>)` → `SalaryPreview`; `None` keeps last month (Settings opened before Reports) |

- [ ] **Step 1: Write the failing test.**

```rust
// tests/ipc.rs
#[test]
fn report_commands_round_trip() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let _: EntryView = ipc.call("create_entry", json!({ "fields": { "description": "x", "project_id": null, "tag_ids": [], "billable": true }, "span": { "date": "2026-11-02", "from": "09:00", "to": "17:00" } }));
    let nov = json!({ "start": "2026-11-01", "end": "2026-11-30" });
    let filter = json!({ "project_id": null, "tag_id": null, "billable": "any" });
    let view: ReportView = ipc.call("get_report", json!({ "query": { "period": nov, "filter": filter, "group_by": "project", "detail_limit": 50 } }));
    assert_eq!((view.kpis.worked.hours.as_str(), view.detail.rows[0].entry.description.as_str()), ("8", "x"));
    let presets: Vec<PresetView> = ipc.call("report_presets", json!({}));
    assert_eq!((presets.len(), presets[5].kind), (9, PresetKind::LastMonth));
    let shifted: PeriodView = ipc.call("shift_period", json!({ "period": nov, "direction": -1 }));
    assert_eq!((shifted.start.as_str(), shifted.end.as_str()), ("2026-10-01", "2026-10-31"));
    let refused = ipc.call_error("get_report", json!({ "query": { "period": { "start": "2026-11-30", "end": "2026-11-01" }, "filter": filter, "group_by": "project", "detail_limit": 50 } }));
    assert_eq!((refused.code.as_str(), refused.message.as_str()), ("invalid_input", "Pick a valid period"));
    let preview: SalaryPreview = ipc.call("salary_preview", json!({ "period": nov }));
    assert_eq!((preview.period_label.as_str(), preview.worked.as_str()), ("Nov 1 – Nov 30, 2026", "8:00"));
}
```

  The existing `month_override_and_salary_preview_commands` keeps `json!({})` and its last-month assertion (the `None` path).
- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test ipc -- --test-threads=1`. Expected: FAIL (unknown command).
- [ ] **Step 3: Implement** `reports.rs`, the `salary_preview` argument and the three registry entries.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Regenerate and lint.** `pnpm types`, then `pnpm lint:rust`. Expected new files in `ui/src/types/generated/`: `GroupBy`, `PresetKind`, `PeriodInput`, `PeriodView`, `PresetView`, `BillableChoice`, `ReportFilterInput`, `ReportQuery`, `DurationKpi`, `MoneyKpi`, `StatusTone`, `RequiredNote`, `ReportKpis`, `ChartBarView`, `ChartView`, `GroupView`, `WeeklyCellView`, `WeeklyRowView`, `WeeklyView`, `DetailRowView`, `DetailPage`, `FilterOption`, `FilterOptions`, `ReportView`. No `bigint`. Clippy and fmt clean.
- [ ] **Step 6: Commit.** `git commit -m "feat(app): report, preset and shift commands; salary preview takes the period"`

---

### Task 7: UI bridge and the stores Reports leans on

Also folds in the plan-3 minors: the `Uses last month.` footnote and `clearError` clearing a row's error.

**Files:**
- Create: `ui/src/services/ReportsService.ts`, `ui/src/services/__tests__/ReportsService.test.ts`
- Modify: `ui/src/constants/{commands,settings}.ts`, `ui/src/types/api.ts`, `ui/src/services/SettingsService.ts`, `ui/src/stores/{SettingsStore,MonthOverrideStore,TrackerStore}.ts`, `ui/src/screens/settings/MonthOverrides.svelte`, `ui/src/stores/__tests__/support/FakeSettingsApi.ts`
- Test: `ui/src/services/__tests__/{ReportsService,SettingsService}.test.ts`, `ui/src/stores/__tests__/{SettingsStore,MonthOverrideStore,TrackerStore}.test.ts`, `ui/src/screens/settings/__tests__/{SettingsScreen,MonthOverrides}.test.ts` (rerun)

**Interfaces:**
- Consumes: Task 6 commands and generated types.
- Produces:
  - `COMMANDS` gains `getReport: "get_report"`, `reportPresets: "report_presets"`, `shiftPeriod: "shift_period"`.
  - `types/api.ts`:
    ```ts
    export interface ReportsApi {
      getReport(query: ReportQuery): Promise<ReportView>;
      presets(): Promise<PresetView[]>;
      shiftPeriod(period: PeriodInput, direction: number): Promise<PeriodView>;
    }
    // SettingsApi.salaryPreview(period: PeriodInput | null): Promise<SalaryPreview>
    ```
    `ReportsService` sends `{ query }`, nothing, `{ period, direction }`; `SettingsService.salaryPreview` sends `{ period }`.
  - `SettingsStore(api, toasts, period: Readable<PeriodInput | null> = readable(null))`: `load` and `refreshPreview` pass `get(period)`.
  - `SETTINGS_TEXT.previewFootnote = "Uses the period picked in Reports."`
  - `MonthOverrideStore.setHours(yearMonth, hours)` and `remove(yearMonth)` return `Promise<boolean>` (true when saved). `clearError(yearMonth: string | null): void` clears only when the current error belongs to that row; `MonthOverrides.svelte`'s add-row Cancel passes `null`.
  - `TrackerStore(api, toasts, onchange: () => void = () => {})` calls `onchange()` after a successful `saveEdit`, `deleteEntry` and Undo restore.

- [ ] **Step 1: Write the failing tests.**

```ts
// ReportsService.test.ts
it("invokes the report commands with snake_case arguments", async () => {
  const calls = IpcRecorder.start({});
  const s = new ReportsService();
  await s.getReport(query); await s.presets(); await s.shiftPeriod({ start: "2026-11-01", end: "2026-11-30" }, -1);
  expect(calls).toEqual([["get_report", { query }], ["report_presets", {}], ["shift_period", { period: { start: "2026-11-01", end: "2026-11-30" }, direction: -1 }]]);
});
// SettingsService.test.ts: salaryPreview(nov) records ["salary_preview", { period: nov }]

// SettingsStore.test.ts
it("asks for the preview of the Reports period", async () => {
  const period = writable<PeriodInput | null>(null);
  const store = new SettingsStore(api, toasts, period);
  await store.load(); expect(api.salaryPreview).toHaveBeenLastCalledWith(null);
  period.set(nov); await store.refreshPreview(); expect(api.salaryPreview).toHaveBeenLastCalledWith(nov);
});

// MonthOverrideStore.test.ts
it("setHours and remove report success; clearError leaves other rows' errors", async () => {
  expect(await store.setHours("2026-11", "120")).toBe(true);
  api.set.mockRejectedValueOnce({ code: "invalid_input", message: "Enter whole hours from 0 to 744" });
  expect(await store.setHours("2026-11", "999")).toBe(false);
  store.clearError(null);
  expect(get(store.error)).toEqual({ yearMonth: "2026-11", message: "Enter whole hours from 0 to 744" });
  store.clearError("2026-11"); expect(get(store.error)).toBeNull();
  expect(await store.remove("2026-11")).toBe(true);
});

// TrackerStore.test.ts
it("tells its owner after an edit, a delete and an undo", async () => {
  const onchange = vi.fn(); const store = new TrackerStore(api, toasts, onchange);
  await store.saveEdit(1, fields, span, false); await store.deleteEntry(entry);
  expect(onchange).toHaveBeenCalledTimes(2);
  get(toasts.current)!.action!.run(); await vi.waitFor(() => expect(onchange).toHaveBeenCalledTimes(3));
});
```

  (Use the toast accessor the existing `TrackerStore.test.ts` Undo test already uses.)
- [ ] **Step 2: Run them, one file at a time.** `npx vitest run --config ui/vite.config.ts ui/src/services/__tests__/ReportsService.test.ts --no-file-parallelism`, then each other listed file. Expected: FAIL.
- [ ] **Step 3: Implement** the bridge, the store changes and the footnote.
- [ ] **Step 4: Run every listed file again, one at a time** (including `SettingsScreen.test.ts` and `MonthOverrides.test.ts`; update a footnote assertion if one exists). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): reports bridge; preview follows the Reports period; override and tracker store hooks"`

---

### Task 8: Report period and Reports stores

**Files:**
- Create: `ui/src/stores/{ReportPeriodStore,ReportsStore}.ts`, `ui/src/types/reports.ts`, `ui/src/constants/reports.ts`, `ui/src/stores/__tests__/support/FakeReportsApi.ts`, `ui/src/test/ReportFixture.ts`
- Test: `ui/src/stores/__tests__/{ReportPeriodStore,ReportsStore}.test.ts`

**Interfaces:**
- Consumes: Task 7 `ReportsApi`; `ErrorReporter.run`.
- Produces:
  - `types/reports.ts`: `ReportTab = "summary" | "detailed" | "weekly"`; `PresetChoice = PresetKind | "custom"`; `ShiftDirection = -1 | 1`.
  - `constants/reports.ts` (data only): `DETAIL_PAGE_SIZE = 50`, `DEFAULT_PRESET: PresetKind = "lastMonth"`, `EMPTY_FILTER: ReportFilterInput = { project_id: null, tag_id: null, billable: "any" }`, `DEFAULT_GROUP_BY: GroupBy = "project"`, `DEFAULT_TAB: ReportTab = "summary"`, `SPLIT_TOP = 6`, plus the copy of Global Constraints (`REPORTS_TEXT`, option lists for tabs, billable and group by, the presets' `Custom range`).
  - **`ReportPeriodStore(api: ReportsApi, toasts: ToastStore)`:**
    - `period: Readable<PeriodInput | null>`, `preset: Readable<PresetChoice>`, `presets: Readable<PresetView[]>`;
    - `load(): Promise<void>` refreshes `presets` every time; sets `period` to the `DEFAULT_PRESET` preset only while it is `null`;
    - `choose(period: PeriodInput, preset: PresetChoice): void`;
    - `shift(direction: ShiftDirection): Promise<boolean>` — `api.shiftPeriod`, then `preset` becomes `"custom"` (mockup); false on failure.
  - **`ReportsStore(api: ReportsApi, period: ReportPeriodStore, toasts: ToastStore)`:**
    - `view: Readable<ReportView | null>`, `tab: Readable<ReportTab>`, `filter: Readable<ReportFilterInput>`, `groupBy: Readable<GroupBy>`, `filtersActive: Readable<boolean>`;
    - `load(): Promise<void>` (`period.load()` then fetch); `reload(): Promise<void>` (no-op before the first `load`);
    - `setTab(tab)` (no fetch); `setFilter(patch: Partial<ReportFilterInput>)`, `clearFilters()`, `setGroupBy(by)`, `shift(direction)`, `applyPeriod(period, preset)` — each resets the detail limit to `DETAIL_PAGE_SIZE` and fetches; `showMore()` adds `DETAIL_PAGE_SIZE` and fetches.
    - **Latest wins:** every fetch takes a sequence number; an answer is applied only if no later fetch has started.
  - **`ReportFixture.view(patch?: Partial<ReportView>): ReportView`** (`ui/src/test/`): the spec example (November; one `Platform API` group 150:45, `27 entries`, `100.0%`, `$2,703.10`; `total_hours` `150:45`, `total_value` `$2,703.10`, `hourly_rate` `$17.93`; KPIs as in Task 3's first test with the note `145h · default` for `2026-11`; a 30-bar chart titled `Hours per day`, target `6:54`, ticks `Nov 1`…`Nov 29`, the Nov 2 bar `92.3`, tone ok, tip `Nov 2: 8:00`; weekly columns `Nov 2–8` / `Nov 9–15`, one row with cells `8:00` / `0:00` (empty), totals `8:00` / `0:00`, total `8:00`; two detail rows, the second with `(no description)`, `count_label` `71 entries`, `has_more` true; options with `Platform API` (id 1) 150:45 and tag `backend` (id 1)). Shared by the UI tests of Tasks 8–13.
  - `FakeReportsApi` (`vi.fn` per method; presets return the nine kinds with `lastMonth` = November 2026; `getReport` returns `ReportFixture.view()`).

- [ ] **Step 1: Write the failing tests.**

```ts
// ReportPeriodStore.test.ts
it("starts on last month and keeps a chosen period across loads", async () => {
  await store.load(); expect(get(store.period)).toEqual({ start: "2026-11-01", end: "2026-11-30" }); expect(get(store.preset)).toBe("lastMonth");
  store.choose(week, "thisWeek"); await store.load();
  expect(get(store.period)).toEqual(week); expect(api.presets).toHaveBeenCalledTimes(2);
});
it("shifting asks Rust and marks the period custom", async () => {
  await store.load(); api.shiftPeriod.mockResolvedValueOnce({ start: "2026-10-01", end: "2026-10-31", label: "Oct 1 – Oct 31, 2026" });
  expect(await store.shift(-1)).toBe(true);
  expect(get(store.period)).toEqual({ start: "2026-10-01", end: "2026-10-31" }); expect(get(store.preset)).toBe("custom");
});

// ReportsStore.test.ts
it("loads with the default query", async () => {
  await reports.load();
  expect(api.getReport).toHaveBeenLastCalledWith({ period: nov, filter: EMPTY_FILTER, group_by: "project", detail_limit: 50 });
  expect(get(reports.view)?.period.label).toBe("Nov 1 – Nov 30, 2026");
});
it("filters reset paging; show more pages by 50; tabs do not fetch", async () => {
  await reports.load(); await reports.showMore();
  expect(api.getReport).toHaveBeenLastCalledWith(expect.objectContaining({ detail_limit: 100 }));
  await reports.setFilter({ project_id: 1 });
  expect(api.getReport).toHaveBeenLastCalledWith(expect.objectContaining({ detail_limit: 50, filter: { ...EMPTY_FILTER, project_id: 1 } }));
  expect(get(reports.filtersActive)).toBe(true);
  reports.setTab("weekly"); expect(api.getReport).toHaveBeenCalledTimes(3);
  await reports.clearFilters(); expect(get(reports.filtersActive)).toBe(false);
});
it("shows the answer to the last request even when an older one resolves later", async () => {
  await reports.load();
  let releaseSlow!: (v: ReportView) => void;
  api.getReport.mockImplementationOnce(() => new Promise((r) => (releaseSlow = r)));
  const slow = reports.setGroupBy("tag");
  api.getReport.mockResolvedValueOnce(ReportFixture.view({ total_hours: "new" }));
  await reports.setGroupBy("day");
  releaseSlow(ReportFixture.view({ total_hours: "old" })); await slow;
  expect(get(reports.view)?.total_hours).toBe("new");
});
it("reload does nothing before the first load", async () => {
  await reports.reload(); expect(api.getReport).not.toHaveBeenCalled();
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** both stores, the types, constants, fixture and fake.
- [ ] **Step 4: Run both again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): report period and reports stores"`

---

### Task 9: RangePicker and the shared MonthGrid

**Files:**
- Create: `ui/src/components/{MonthGrid,RangePicker}.svelte`, `ui/src/services/RangeDraft.ts`
- Modify: `ui/src/components/{DatePicker,Popover}.svelte`, `ui/src/services/DateText.ts`, `ui/src/types/calendar.ts`, `ui/src/constants/{icons,reports}.ts`
- Test: `ui/src/services/__tests__/{RangeDraft,DateText}.test.ts`, `ui/src/components/__tests__/RangePicker.test.ts`, `ui/src/components/__tests__/DatePicker.test.ts` (rerun)

**Interfaces:**
- Consumes: `CalendarMonth`, `DateText`, `Popover`, `IconButton`, `Button`; Task 8 `PresetChoice`.
- Produces:
  - `DateText.full(date: Date): string` → `Nov 1, 2026`.
  - `CellMark = "selected" | "inside" | "none"` in `types/calendar.ts`.
  - **`MonthGrid.svelte`** props `{ year: number; month0: number; mark: (iso: string) => CellMark; onpick: (date: Date) => void }`: weekday headers and the day cells with the classes and aria (`DateText.dayLabel`, `aria-pressed` = selected) that `DatePicker` has today; `inside` cells get `var(--soft)`. `DatePicker` renders its grid through `MonthGrid` (no behavior change).
  - `Popover` gains `align?: "start" | "end"` (`end` sets `right: 0; left: auto`).
  - **`RangeDraft`** (immutable value class; every method returns a new draft):
    - `static open(period: PeriodInput, preset: PresetChoice): RangeDraft`;
    - `pickDay(iso: string): RangeDraft` (mockup `pickDay`: first click starts a range, preset becomes `custom`; second click orders the two ends);
    - `choosePreset(preset: PresetView): RangeDraft`; `chooseCustom(): RangeDraft`;
    - `step(months: number): RangeDraft` (moves the left month in view);
    - getters `view: number` (a `CalendarMonth.monthIndex`), `preset`, `fromLabel`, `toLabel` (`—` while the end is open), `hint`;
    - `mark(iso: string): CellMark`; `result(): { period: PeriodInput; preset: PresetChoice }` (an open end means a single day).
    - Day counts come from `Date.UTC` differences so a DST change never makes 29.96 days.
  - **`RangePicker.svelte`** props `{ label: string; period: PeriodInput | null; preset: PresetChoice; presets: PresetView[]; onapply: (period: PeriodInput, preset: PresetChoice) => void }`:
    - opener `.btn` with the `calendar` icon and `label`, `aria-expanded`;
    - `Popover` (`ariaLabel "Pick a period"`, width `640px`, `align "end"`): a preset column (one `button` per preset plus `Custom range`, `aria-pressed` on the current one, styled like the mockup `ps` buttons), then From/To read-only boxes (`.mono`, 128px, not inputs), `Previous month` / `Next month`, two `MonthGrid`s (view and view + 1), and a footer with the hint, `Cancel` and `Apply` (primary).
    - Opening starts a fresh `RangeDraft` from the props; `Apply` calls `onapply(result)` and closes; `Cancel`, Escape and the scrim close without applying.
  - `icons.ts` gains `folder`, `layers`, `dollar`, `download` (mockup paths; `dollar` = feather dollar-sign).

- [ ] **Step 1: Write the failing tests.**

```ts
// RangeDraft.test.ts
it("follows the mockup's two-click range", () => {
  const draft = RangeDraft.open({ start: "2026-11-01", end: "2026-11-30" }, "lastMonth");
  expect([draft.fromLabel, draft.toLabel, draft.hint]).toEqual(["Nov 1, 2026", "Nov 30, 2026", "30 days selected"]);
  const first = draft.pickDay("2026-11-20");
  expect([first.preset, first.toLabel, first.hint, first.mark("2026-11-20")]).toEqual(["custom", "—", "Now click the end date", "selected"]);
  expect(first.result().period).toEqual({ start: "2026-11-20", end: "2026-11-20" });
  const second = first.pickDay("2026-11-10");
  expect([second.mark("2026-11-15"), second.mark("2026-11-10"), second.mark("2026-11-21"), second.hint]).toEqual(["inside", "selected", "none", "11 days selected"]);
  expect(second.result()).toEqual({ period: { start: "2026-11-10", end: "2026-11-20" }, preset: "custom" });
});
it("a preset fills the range and moves the view to its start", () => {
  const draft = RangeDraft.open(nov, "lastMonth").choosePreset(thisYear);
  expect(draft.result()).toEqual({ period: { start: "2026-01-01", end: "2026-12-31" }, preset: "thisYear" });
  expect(draft.view).toBe(2026 * 12);
});
it("counts days across a DST change", () => {
  expect(RangeDraft.open({ start: "2026-03-01", end: "2026-03-31" }, "custom").hint).toBe("31 days selected");
});
// DateText.test.ts: DateText.full(new Date(2026, 10, 1)) === "Nov 1, 2026"

// RangePicker.test.ts
it("applies a preset", async () => {
  const onapply = vi.fn();
  const { getByRole } = render(RangePicker, { label: "Nov 1 – Nov 30, 2026", period: nov, preset: "lastMonth", presets, onapply });
  await user.click(getByRole("button", { name: /Nov 1 – Nov 30, 2026/ }));
  expect(getByRole("button", { name: "Last month" })).toHaveAttribute("aria-pressed", "true");
  expect(getByText("November 2026")).toBeInTheDocument(); expect(getByText("December 2026")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Last week" })); await user.click(getByRole("button", { name: "Apply" }));
  expect(onapply).toHaveBeenCalledWith(lastWeek.period_input, "lastWeek");
  expect(queryByRole("dialog", { name: "Pick a period" })).toBeNull();
});
it("picks a custom range on the calendar; Cancel applies nothing", async () => {
  // open; click the day buttons labelled for Nov 10 and Nov 20 (DateText.dayLabel); Apply
  expect(onapply).toHaveBeenCalledWith({ start: "2026-11-10", end: "2026-11-20" }, "custom");
  // open again, click a day, Cancel -> onapply still called once
});
```

  (`lastWeek.period_input` = `{ start, end }` of that preset's `PeriodView`. Pin the clock with `vi.useFakeTimers({ shouldAdvanceTime: true }); vi.setSystemTime(new Date(2026, 11, 13, 12))` so no November day is labelled Today or Yesterday.)
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** `DateText.full`, `MonthGrid` (then move `DatePicker` onto it), `Popover.align`, `RangeDraft`, `RangePicker` and the icons.
- [ ] **Step 4: Run the four files again, one at a time** (`DatePicker.test.ts` proves the refactor). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): RangePicker with presets and two-month calendar; shared MonthGrid"`

---

### Task 10: Reports header and filter row

**Files:**
- Create: `ui/src/screens/reports/{ReportsHeader,ReportFilters}.svelte`, `ui/src/services/{ReportPickerItems,ReportsCopy}.ts`
- Modify: `ui/src/components/Picker.svelte` (+ `icon`), `ui/src/constants/reports.ts`
- Test: `ui/src/screens/reports/__tests__/{ReportsHeader,ReportFilters}.test.ts`, `ui/src/services/__tests__/ReportPickerItems.test.ts`, `ui/src/components/__tests__/Picker.test.ts` (rerun)

**Interfaces:**
- Consumes: Task 8 types and constants, Task 9 `RangePicker`; `Picker`, `Segmented`, `Button`, `Icon`.
- Produces:
  - `Picker` gains `icon?: IconName`, drawn muted before the dot (mockup filter buttons).
  - **`ReportPickerItems`**: `projects(options: FilterOptions): PickerItem<number | null>[]` (`All projects` with `meta = all_hours`, then each project with color, hours meta, a separator before the first); `tags(options): PickerItem<number | null>[]` (`All tags` without meta, then tags with meta).
  - **`ReportsCopy`** (text with values): `groupTitle(by: GroupBy)` → `By project`; `groupColumn(by)` → `Project`; `valueNote(rate: string)`; `targetNote(target: string)` → `dashed line = target 6:54`; `editRequired(monthLabel)`, `requiredField(monthLabel)`.
  - **`ReportsHeader.svelte`** props `{ tab: ReportTab; ontab: (tab: ReportTab) => void; label: string; period: PeriodInput | null; preset: PresetChoice; presets: PresetView[]; onshift: (direction: ShiftDirection) => void; onapply: (period: PeriodInput, preset: PresetChoice) => void; onexport: () => void }` — mockup layout: `Reports` h1 (24px) and the tab `Segmented` on the left; `‹` (`Previous period`), `RangePicker`, `›` (`Next period`) and the primary `Export` (download icon) on the right; wraps.
  - **`ReportFilters.svelte`** props `{ options: FilterOptions; filter: ReportFilterInput; groupBy: GroupBy; active: boolean; onfilter: (patch: Partial<ReportFilterInput>) => void; ongroup: (by: GroupBy) => void; onclear: () => void }` — four `Picker`s (icons `folder`, `tag`, `dollar`, `layers`; `neutral` null / null / `"any"`; group picker prefix `Group by`, no neutral), then `Clear filters` (accent text, transparent border) only while `active`.

- [ ] **Step 1: Write the failing tests.**

```ts
// ReportFilters.test.ts — options from ReportFixture (Platform API 150:45, tag backend)
it("shows hours per option and sends the picked filter", async () => {
  const onfilter = vi.fn();
  const { getByRole } = render(ReportFilters, { options, filter: EMPTY_FILTER, groupBy: "project", active: false, onfilter, ongroup, onclear });
  await user.click(getByRole("button", { name: "Filter by project: All projects" }));
  expect(getByRole("option", { name: /Platform API.*150:45/ })).toBeInTheDocument();
  await user.click(getByRole("option", { name: /Platform API/ }));
  expect(onfilter).toHaveBeenCalledWith({ project_id: 1 });
  await user.click(getByRole("button", { name: "Filter by billable: Any billing" }));
  await user.click(getByRole("option", { name: "Billable only" }));
  expect(onfilter).toHaveBeenLastCalledWith({ billable: "yes" });
  expect(queryByRole("button", { name: "Clear filters" })).toBeNull();
});
it("an active filter stays named and highlighted, and can be cleared", async () => {
  const { getByRole } = render(ReportFilters, { options, filter: { ...EMPTY_FILTER, project_id: 1 }, groupBy: "project", active: true, onfilter, ongroup, onclear });
  expect(getByRole("button", { name: "Filter by project: Platform API" })).toHaveClass("active");
  await user.click(getByRole("button", { name: "Clear filters" })); expect(onclear).toHaveBeenCalled();
});
it("group by", async () => {
  await user.click(getByRole("button", { name: "Group by: Group by Project" }));
  await user.click(getByRole("option", { name: "Description" })); expect(ongroup).toHaveBeenCalledWith("description");
});

// ReportsHeader.test.ts
it("tabs, shifting and export", async () => {
  await user.click(getByRole("button", { name: "Weekly" })); expect(ontab).toHaveBeenCalledWith("weekly");
  await user.click(getByRole("button", { name: "Previous period" })); expect(onshift).toHaveBeenCalledWith(-1);
  await user.click(getByRole("button", { name: "Next period" })); expect(onshift).toHaveBeenCalledWith(1);
  await user.click(getByRole("button", { name: "Export" })); expect(onexport).toHaveBeenCalled();
  expect(getByRole("heading", { name: "Reports" })).toBeInTheDocument();
});

// ReportPickerItems.test.ts
it("puts All first with the total and separates the list", () => {
  const items = ReportPickerItems.projects(options);
  expect(items[0]).toMatchObject({ value: null, label: "All projects", meta: "150:45" });
  expect(items[1]).toMatchObject({ value: 1, label: "Platform API", color: "#4C8DFF", meta: "150:45", separator: true });
  expect(ReportPickerItems.tags(options)[0]).toEqual({ value: null, label: "All tags" });
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the `Picker` icon, `ReportPickerItems`, `ReportsCopy` and the two components.
- [ ] **Step 4: Run the four files again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): reports header and filter row"`

---

### Task 11: KPI tiles and the Required tile's override editor

**Files:**
- Create: `ui/src/screens/reports/{KpiTiles,RequiredTile}.svelte`, `ui/src/services/KpiParts.ts`
- Modify: `ui/src/components/{Kpi,ProgressBar}.svelte`, `ui/src/types/reports.ts` (+ `KpiPart`)
- Test: `ui/src/components/__tests__/Kpi.test.ts`, `ui/src/services/__tests__/KpiParts.test.ts`, `ui/src/screens/reports/__tests__/KpiTiles.test.ts`

**Interfaces:**
- Consumes: Task 7 `MonthOverrideStore.{setHours, remove, clearError, error}`; Task 10 `ReportsCopy`; `TextField`, `Button`.
- Produces:
  - `KpiPart = { text: string; kind: "value" | "unit" | "currency" }`.
  - **`KpiParts`**: `duration(kpi: DurationKpi): KpiPart[]` → `[sign+hours value, "h" unit, minutes value, "m" unit]` (minutes pair only when present); `money(kpi: MoneyKpi): KpiPart[]` → prefix currency (when non-empty), amount value, suffix currency (when non-empty).
  - **`Kpi.svelte`** (not used anywhere yet) becomes `{ label: string; parts: KpiPart[]; tone?: "ok" | "warn" | "danger"; money?: boolean; children?: Snippet }`; `unit` parts get `.u`, `currency` parts get `.u .cur` (inherit color, opacity .75, margins as the mockup `kp`); `money` adds `.money`.
  - `ProgressBar` tone gains `"warn"`.
  - **`KpiTiles.svelte`** props `{ kpis: ReportKpis; overrides: MonthOverrideStore }` — the mockup grid (`repeat(auto-fit, minmax(220px, 1fr))`, gap 14px, cards padding 16px): Worked (progress bar `ok` when `met` else `warn`, value `progress_percent / 100`, note below), `RequiredTile`, the difference tile (tone from `difference_tone`), Salary (`okSoft` card, transparent border, `money`, tone ok, note).
  - **`RequiredTile.svelte`** props `{ kpi: DurationKpi; note: RequiredNote; overrides: MonthOverrideStore }`:
    - note text; when `note.month` is set, an accent link-style `Edit` button (aria `Edit required hours for {month_label}`);
    - Edit opens an inline row: `TextField` (hidden label `Required hours for {month_label}`, value `String(note.hours)`, numeric, 72px), `Save`, `Cancel`, and `Use default` when `note.overridden`;
    - Save → `overrides.setHours(month, text)`; `true` closes the row. Use default → `overrides.remove(month)`. Cancel closes and `clearError(month)`;
    - a refusal shows `$error.message` under the field while `$error.yearMonth === note.month`; the row stays open.
    - The reports and preview refresh through the override store's `onchange` (wired in Task 13).

- [ ] **Step 1: Write the failing tests.**

```ts
// KpiParts.test.ts
it("splits durations and money", () => {
  expect(KpiParts.duration({ sign: "+", hours: "5", minutes: "45" })).toEqual([
    { text: "+5", kind: "value" }, { text: "h", kind: "unit" }, { text: "45", kind: "value" }, { text: "m", kind: "unit" }]);
  expect(KpiParts.duration({ sign: "", hours: "145", minutes: null })).toHaveLength(2);
  expect(KpiParts.money({ prefix: "", amount: "2,703", suffix: "IRT" })).toEqual([{ text: "2,703", kind: "value" }, { text: "IRT", kind: "currency" }]);
});
// Kpi.test.ts: render({ label: "Worked", parts: KpiParts.duration(...) }) -> "150" and "45" shown, "h" has class "u"; ProgressBar tests unchanged

// KpiTiles.test.ts — kpis from ReportFixture; FakeMonthOverrideApi
it("renders the four tiles like the mockup", () => {
  expect(getByText("1 entry · 104% of required")).toBeInTheDocument();
  expect(getByRole("progressbar")).toHaveAttribute("aria-valuenow", "100");
  expect(getByText("Extra hours")).toBeInTheDocument(); expect(getByText("Paid at 1×")).toBeInTheDocument();
  expect(getByText("2,703.10")).toBeInTheDocument(); expect(getByText("Monthly salary, overtime at 1×")).toBeInTheDocument();
  expect(getByText("145h · default")).toBeInTheDocument();
});
it("edits this month's required hours inline", async () => {
  await user.click(getByRole("button", { name: "Edit required hours for Nov 2026" }));
  const field = getByLabelText("Required hours for Nov 2026"); expect(field).toHaveValue("145");
  await user.clear(field); await user.type(field, "120"); await user.click(getByRole("button", { name: "Save" }));
  expect(api.set).toHaveBeenCalledWith("2026-11", "120");
  expect(queryByLabelText("Required hours for Nov 2026")).toBeNull();
  expect(queryByRole("button", { name: "Use default" })).toBeNull(); // not overridden
});
it("a refused value keeps the editor open with the message; Use default removes an override", async () => {
  api.set.mockRejectedValueOnce({ code: "invalid_input", message: "Enter whole hours from 0 to 744" });
  // open, type 999, Save -> message shown, field still there
  // re-render with note.overridden = true -> click "Use default" -> api.remove called with "2026-11"
});
it("no Edit link outside a single month", () => {
  // note { text: "145 h a month, spread over working days", month: null, ... } -> no button named /Edit required hours/
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** `KpiParts`, the new `Kpi`, `ProgressBar` warn, `KpiTiles` and `RequiredTile`.
- [ ] **Step 4: Run the three files again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): report KPI tiles with the inline required-hours override"`

---

### Task 12: Summary tab — chart, split list, group table

**Files:**
- Create: `ui/src/screens/reports/{SummaryTab,HoursChart,SplitList,GroupTable}.svelte`
- Modify: `ui/src/styles/controls.css` (shared `.t` table style), `ui/src/screens/projects/ProjectsTable.svelte` (onto `.t`, drop the duplicated rules)
- Test: `ui/src/screens/reports/__tests__/SummaryTab.test.ts`, `ui/src/screens/projects/__tests__/ProjectsScreen.test.ts` (rerun)

**Interfaces:**
- Consumes: Task 8 `ReportFixture`, `SPLIT_TOP`; Task 10 `ReportsCopy`.
- Produces:
  - **`.t`** in `controls.css`: the mockup table rules (`width 100%`, separate borders, 13px; `th, td` padding 10px 12px with a line below; uppercase 11px muted head; no line under the last body row; `tfoot` cells bold with a line above). `ProjectsTable` uses `class="t"` and keeps only its own `min-width` and column-specific rules.
  - **`HoursChart.svelte`** props `{ chart: ChartView }` — the mockup card (`flex: 2 1 420px`): title and `dashed line = target {target}` (`.lbl`); a 180px flex row of bars (`flex: 1`, `min-width: 2px`, radius 3px 3px 0 0, `height: {height_percent}%`, class `bar-col` plus `ok` / `warn` from `tone`, which set `var(--ok)` / `var(--warn)`, `title = tip`); the dashed target line absolutely placed at `bottom: {target_percent}%`; the ticks row (mono 11px, space-between). Container `role="img"` with `aria-label` = `{title}, {targetNote}`.
  - **`SplitList.svelte`** props `{ title: string; groups: GroupView[] }` — the first `SPLIT_TOP` groups: dot, name (ellipsis), share (mono), and a 6px track with a fill of `width: {share}` in the group color.
  - **`GroupTable.svelte`** props `{ column: string; groups: GroupView[]; totalHours: string; totalValue: string }` — the five columns and widths of Global Constraints, `min-width: 560px`, inside an `overflow-x: auto` card; footer `Total`, blank, `totalHours`, `100%`, `totalValue`.
  - **`SummaryTab.svelte`** props `{ view: ReportView; groupBy: GroupBy }` — chart and split list side by side (wrap, gap 14px), then the table, then the 12px muted footnote `ReportsCopy.valueNote(view.hourly_rate)`.

- [ ] **Step 1: Write the failing test.**

```ts
// SummaryTab.test.ts
it("draws the chart from Rust's numbers", () => {
  const view = ReportFixture.view();
  const { getByRole, getByText } = render(SummaryTab, { view, groupBy: "project" });
  expect(getByText("Hours per day")).toBeInTheDocument();
  expect(getByText("dashed line = target 6:54")).toBeInTheDocument();
  const chart = getByRole("img", { name: /Hours per day/ });
  expect(chart.querySelectorAll(".bar-col")).toHaveLength(30);
  const bar = chart.querySelector<HTMLElement>('[title="Nov 2: 8:00"]')!;
  expect(bar.style.height).toBe("92.3%"); expect(bar).toHaveClass("ok");
  expect(getByText("Nov 29")).toBeInTheDocument();
});
it("shows the top six in the split list and every group in the table", () => {
  const groups = Array.from({ length: 7 }, (_, i) => ({ ...ReportFixture.view().groups[0], key: String(i), name: `G${i}` }));
  const { getAllByText, getByRole } = render(SummaryTab, { view: ReportFixture.view({ groups }), groupBy: "tag" });
  expect(getAllByText("G6")).toHaveLength(1); // table only
  expect(getAllByText("G0")).toHaveLength(2); // split list and table
  expect(getByText("By tag")).toBeInTheDocument(); expect(getByRole("columnheader", { name: "Tag" })).toBeInTheDocument();
});
it("totals and the value footnote", () => {
  // footer row: "Total", "150:45", "100%", "$2,703.10"
  expect(getByText("Value = hours × effective hourly rate ($17.93/h). Salary also counts overtime at the overtime rate, from Settings › Pay.")).toBeInTheDocument();
});
```

  (`.bar-col` is the bar element's class; `.ok` / `.warn` its tone class, which sets the background.)
- [ ] **Step 2: Run it.** Expected: FAIL.
- [ ] **Step 3: Implement** the `.t` style, the four components, and move `ProjectsTable` onto `.t`.
- [ ] **Step 4: Run `SummaryTab.test.ts`, then `ProjectsScreen.test.ts`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): reports summary tab with chart, split list and group table"`

---

### Task 13: Detailed and Weekly tabs, the Reports screen and App wiring

**Files:**
- Create: `ui/src/screens/reports/{DetailTab,WeeklyTab,ReportsScreen}.svelte`, `ui/src/screens/tracker/EntryEditor.svelte`
- Modify: `ui/src/screens/tracker/TrackerScreen.svelte` (uses `EntryEditor`), `ui/src/layout/AppShell.svelte` (+ `reports` snippet), `ui/src/layout/__tests__/AppShellHarness.svelte`, `ui/src/App.svelte`, `ui/src/constants/messages.ts`
- Test: `ui/src/screens/reports/__tests__/{DetailTab,WeeklyTab,ReportsScreen}.test.ts`, `ui/src/screens/tracker/__tests__/TrackerScreen.test.ts` (rerun), `ui/src/layout/__tests__/AppShell.test.ts`

**Interfaces:**
- Consumes: Tasks 7–12; plan 2 `EntryDialog`, `EntryForm.fromEntry`, `TrackerStore.{editing, openEdit, closeEdit, saveEdit, deleteEntry}`, `CatalogStore.{projects, tags}`.
- Produces:
  - **`EntryEditor.svelte`** props `{ tracker: TrackerStore; catalog: CatalogStore }`: the `{#if $editing}<EntryDialog …/>{/if}` block moved out of `TrackerScreen` unchanged; both screens render it.
  - **`DetailTab.svelte`** props `{ detail: DetailPage; worked: string; onedit: (entry: EntryView) => void; ondelete: (entry: EntryView) => void; onmore: () => void }` — the mockup table (`min-width: 820px`, the seven columns of Global Constraints; muted description when `description_muted`; dot + project; mono time and duration; two `IconButton`s `Edit entry` / `Delete entry`); footer `count_label`, `Total`, `worked`; `Show 50 more` below, centered, only when `has_more`.
  - **`WeeklyTab.svelte`** props `{ weekly: WeeklyView; column: string }` — `min-width: 720px`; first column 26%, one right-aligned mono column per week, `Total` 11%; muted text when `empty`; bold row totals; footer totals with `weekly.total` in `var(--accent)` (class `grand`).
  - **`ReportsScreen.svelte`** props `{ reports: ReportsStore; period: ReportPeriodStore; overrides: MonthOverrideStore; tracker: TrackerStore; catalog: CatalogStore; onexport: () => void }`:
    - `onMount` → `reports.load()`;
    - `ReportsHeader` (label `$view?.period.label ?? ""`), `ReportFilters`, `KpiTiles`, the empty card when `view.empty`, then the current tab (`SummaryTab`, `DetailTab` with `worked = view.total_hours`, `onedit = tracker.openEdit`, `ondelete = tracker.deleteEntry`, `onmore = reports.showMore`, or `WeeklyTab`), and `EntryEditor`;
    - nothing but the header while `$view` is `null`.
  - `AppShell` takes `reports: Snippet` and renders it for `"reports"` (the placeholder stays for Calendar).
  - **`App.svelte`** creates `ReportPeriodStore` and `ReportsStore` over one `ReportsService`; passes `reportPeriod.period` to `SettingsStore`; `TrackerStore`'s `onchange` = `() => void reportsStore.reload()`; `MonthOverrideStore`'s `onchange` = `() => { void settingsStore.refreshPreview(); void reportsStore.reload(); }`; `onexport` = `() => toasts.show(MESSAGES.exportSoon)` with `MESSAGES.exportSoon = "Export comes in the next version."`.

- [ ] **Step 1: Write the failing tests.**

```ts
// DetailTab.test.ts
it("lists rows with actions and pages", async () => {
  const detail = ReportFixture.view().detail; // 2 rows, has_more true, count_label "71 entries"
  const { getByRole, getAllByRole, getByText } = render(DetailTab, { detail, worked: "150:45", onedit, ondelete, onmore });
  expect(getByText("(no description)")).toHaveClass("muted");
  await user.click(getAllByRole("button", { name: "Edit entry" })[0]); expect(onedit).toHaveBeenCalledWith(detail.rows[0].entry);
  await user.click(getAllByRole("button", { name: "Delete entry" })[1]); expect(ondelete).toHaveBeenCalledWith(detail.rows[1].entry);
  await user.click(getByRole("button", { name: "Show 50 more" })); expect(onmore).toHaveBeenCalled();
  expect(getByText("71 entries")).toBeInTheDocument();
});
it("no Show more on the last page", () => { /* has_more false -> queryByRole("button", { name: "Show 50 more" }) is null */ });

// WeeklyTab.test.ts
it("weeks as columns, zero cells muted, grand total in accent", () => {
  // ReportFixture weekly: columns ["Nov 2–8", "Nov 9–15"], one row cells 8:00 / 0:00
  expect(getByRole("columnheader", { name: "Nov 9–15" })).toBeInTheDocument();
  expect(getAllByText("0:00")[0]).toHaveClass("muted");
  expect(container.querySelector("tfoot .grand")).toHaveTextContent("8:00");
});

// ReportsScreen.test.ts — FakeReportsApi, FakeMonthOverrideApi, FakeTrackerApi, FakeCatalogApi
it("loads the default period and switches tabs without refetching", async () => {
  render(ReportsScreen, props);
  expect(await findByText("Nov 1 – Nov 30, 2026")).toBeInTheDocument();
  expect(getByText("Hours per day")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Detailed" }));
  expect(getAllByRole("button", { name: "Edit entry" })).toHaveLength(2);
  await user.click(getByRole("button", { name: "Weekly" }));
  expect(getByRole("columnheader", { name: "Nov 2–8" })).toBeInTheDocument();
  expect(reportsApi.getReport).toHaveBeenCalledTimes(1);
});
it("shows the empty message", async () => { /* getReport -> ReportFixture.view({ empty: true }) -> "No time entries match this period and these filters." */ });
it("edits an entry from the Detailed tab and reloads after saving", async () => {
  // Detailed -> Edit entry -> dialog "Edit entry" open -> Save -> trackerApi.updateEntry called; getReport called again
});
it("Export calls onexport", async () => { /* click Export -> onexport called */ });

// AppShell.test.ts
it("renders the reports snippet on Reports", async () => { /* click nav Reports -> harness reports text shown */ });
```

  (Adapt the dialog title and Save button name to the ones `EntryDialog.test.ts` already uses.)
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** `EntryEditor` (then `TrackerScreen` on it), the two tabs, `ReportsScreen`, the `AppShell` snippet and `App` wiring.
- [ ] **Step 4: Run every listed file again, one at a time.** Expected: PASS. Then `pnpm check` (svelte-check). Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): Reports screen with detailed and weekly tabs"`

---

### Task 14: Mock backend for Reports

Also folds in the plan-3 minor `pricedBackend` deleting ids `1..500`.

**Files:**
- Create: `ui/src/dev/{MockPeriods,MockReportRows,MockReportSections,MockReport}.ts`
- Modify: `ui/src/dev/{MockBackend,MockPay,MockDb}.ts`, `ui/src/constants/mock.ts`, `ui/src/types/mock.ts`
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- Consumes: the generated report types; `MockDb`, `MockAmount`, `MockSpan`, `DurationText`, `CalendarMonth`.
- Produces (every new class carries the "sanctioned Rust-authoritative duplicate (ruling F12)" comment):
  - **`MockPeriods`** (`now`): `presets(): PresetView[]` (the nine kinds, Rust order and labels), `shift(period, direction): PeriodView` (whole months by months, else by length), `label(start, end): string` (`Nov 1 – Nov 30, 2026`; across years `Dec 1, 2026 – Jan 31, 2027`). `MockPay`'s private `periodLabel` is replaced by it.
  - **`MockReportRows`** (`db`): `rows(period, filter): MockReportRow[]` — finished entries by local start date, each rounded to the setting (moved from `MockPay.rounded`), newest first; `MockReportRow` in `types/mock.ts`.
  - **`MockPay`**: `settle(period, workedMinutes)` with required minutes spread over weekdays per month (overrides included) and the period salary by weekdays; `preview(period: PeriodInput | null)` (null = last month) built on it. Integer math as today.
  - **`MockReportSections`**: `chart(rows, period, required)`, `groups(rows, by, rate)`, `weekly(rows, period, by)` → the view types (rules of Tasks 3–5 and the mockup).
  - **`MockReport`**: `view(query: ReportQuery): ReportView` — KPIs, required note, detail page, filter options, assembled.
  - `MOCK_SEED_DAYS = 75` so last month is fully seeded. `MockDb.clearEntries()` replaces the test's id loop.
  - `MockBackend` registers `get_report`, `report_presets`, `shift_period`, and `salary_preview` with its `period`.

- [ ] **Step 1: Write the failing test** (fixed clock 2026-12-13 12:00 local, as the existing tests).

```ts
it("serves a last-month report whose parts agree", () => {
  const b = new MockBackend(() => FIXED_NOW);
  const presets = b.handle("report_presets", {}) as PresetView[];
  const nov = presets.find((p) => p.kind === "lastMonth")!.period;
  expect(nov.label).toBe("Nov 1 – Nov 30, 2026");
  const view = b.handle("get_report", { query: { period: nov, filter: EMPTY_FILTER, group_by: "project", detail_limit: 50 } }) as ReportView;
  expect(view.empty).toBe(false);
  expect(view.chart.bars).toHaveLength(30);
  expect(view.groups.reduce((n, g) => n + parseInt(g.sub, 10), 0)).toBe(view.entry_count); // one project group per entry
  expect(view.detail.rows).toHaveLength(Math.min(50, view.entry_count));
  expect(view.kpis.required_note.text).toBe("145h · default");
});
it("shifts, filters and previews the Reports period", () => {
  expect((b.handle("shift_period", { period: nov, direction: -1 }) as PeriodView).label).toBe("Oct 1 – Oct 31, 2026");
  const one = b.handle("get_report", { query: { period: nov, filter: { ...EMPTY_FILTER, project_id: 1 }, group_by: "project", detail_limit: 50 } }) as ReportView;
  expect(one.groups.every((g) => g.name === "Platform API")).toBe(true);
  expect(one.kpis.required.hours).toBe("145");
  expect((b.handle("salary_preview", { period: nov }) as SalaryPreview).period_label).toBe("Nov 1 – Nov 30, 2026");
});
it("pricedBackend clears seeded entries without a magic id range", () => { /* existing exact pay assertions still pass on db.clearEntries() */ });
```

- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/dev/__tests__/MockBackend.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** the mock parts.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): mock backend for reports, presets and shifting"`

---

### Task 15: Visual check against the mockup and final checks

**Files:**
- Modify: only what the visual check shows is off (styles, spacing, copy) in Tasks 9–13 files.
- Create: screenshots in `.superpowers/sdd/2026-12-13-tallyhour-04-reports/` (create the folder first).

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|MockReport" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900, dark theme, and go to Reports.
  3. Compare against `docs/images/preview-reports-dark.png` and the mockup (`docs/mockup/app.dc.html` in a second page):
     - header: h1 and tab segment spacing, ‹ range › button sizes (40px), primary Export with the download icon;
     - filter row: icons, bold current label, chevrons, active filter border and soft background, `Clear filters`;
     - KPI grid: four equal tiles, 30px figures with 16px muted units, progress bar 6px, the `okSoft` salary tile, notes 12px muted, the `Edit` link and its inline editor;
     - chart card: 180px bars with 3px gaps, dashed target line, five ticks; split list tracks 6px; the group table header (11px uppercase), mono numbers, footer row;
     - range picker open: 640px card aligned to the right edge of its button, preset column, From/To boxes, two months, the soft range fill, footer hint;
     - Detailed and Weekly tables, `Show 50 more`, horizontal scroll on a narrow (900px) window.
  4. Fix deviations and re-run the affected component tests, one file at a time.
  5. Save: `reports-summary-dark.png`, `reports-range-dark.png` (picker open, custom range half-picked), `reports-filter-dark.png` (project picker open with hours), `reports-required-edit-dark.png` (inline editor open), `reports-detailed-dark.png`, `reports-weekly-dark.png`, `reports-year-dark.png` (This year: monthly chart), `reports-summary-light.png` (theme toggled), and `settings-preview-dark.png` (the preview card says `Uses the period picked in Reports.` and shows the period picked last).
  6. `list_network_requests`: nothing leaves `localhost`.
  7. Stop the dev server.
- [ ] **Step 3: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 4: Commit** the visual fixes, if any: `git add -A && git commit -m "fix(ui): Reports visual fixes"`. `.superpowers/sdd/` is git-ignored, so the screenshots stay local.

---

## Self-review

1. **Spec coverage:**
   - Spec 8 tabs: Tasks 10, 12, 13. Period picker with presets, two-month calendar and ‹ ›: Tasks 2, 6, 8, 9, 10; default last month: Task 8.
   - Filters with hours per option, active highlight, Clear filters: Tasks 5, 10. Group by four ways: Tasks 4, 5, 10.
   - KPI tiles with `150h 45m`, progress green when met, extra amber / missing red, salary green: Tasks 3, 11.
   - Chart with monthly buckets and dashed target: Tasks 4, 12. Split list and table (name, entries, hours, share, value): Tasks 4, 12. Detailed with paging: Tasks 5, 13. Weekly matrix with totals: Tasks 4, 13. Tables keep `H:MM`: Tasks 4, 5.
   - Spec 5 / 7.3: salary follows filters against unfiltered required (Task 5), one settlement per period (core, unchanged), Value without the multiplier and the total Value (Tasks 1, 4, 5). Spec 7.4 rounding in Detailed: Task 5.
   - Spec 7.6 second bullet (Required tile note and inline Edit): Tasks 1, 3, 11, 13.
   - Spec 6.6 `RangePicker`: Task 9. Plan-3 note on the preview period: Tasks 6, 7, 13.
   - Mockup Detailed edit/delete actions: Task 13 (reusing the tracker's dialog and store).
   - Export dialog: plan 5 (header states it; the button toasts until then).
2. **Step scan:** every code step names its file and signature; copy is fixed in Global Constraints; test values are computed (9045 → 104%, 6000 → 69% and $1,793.10, 8700/21 → 6:54, 480/520 → 92.3, 4115/9045 → 45.5%, 2026 → 53 week columns). Comment-only test bodies name their fixture and assertion.
3. **Type consistency:**
   - `PeriodInput { start, end }` is the query, shift and preview argument everywhere (Tasks 2, 5, 6, 7, 8, 9, 14); `PeriodView` adds `label`.
   - `ReportQuery.detail_limit` (Task 5) is what `ReportsStore` pages (Task 8) and the mock reads (Task 14).
   - `StatusTone` serves both the KPI difference and the chart bars (Tasks 3, 4, 11, 12).
   - `MonthOverrideStore.setHours/remove` return `boolean` (Task 7) and `RequiredTile` relies on it (Task 11).
   - `TrackerStore`'s third constructor argument (Task 7) is wired in Task 13.
4. **Review Focus:** items 1–5 have tests in Tasks 8, 5/10, 5, 3 and 4/5.
5. **Proportion:** bodies are left to the implementer; code blocks are test assertions and two interface blocks.
