# Tallyhour Plan 3: Projects, Tags and Settings — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Projects and Settings placeholders with working screens:
- Projects (with this-month hours and estimate progress, the project dialog, archive, restore and delete) and the Tags tab (list with usage counts, add, delete);
- Settings: pay, the per-month required-hours overrides (spec 7.6), report header, tracking switches, theme, a salary preview and the data folder.

**Architecture:**
- Rust (`src-tauri`) gets one service per use case (`ProjectService`, `TagService`, `SettingsService`, `MonthOverrideService`, `SalaryPreviewService`), view mappers in `views/`, and thin commands. All parsing and validation of typed values (amounts, hours, times, estimates, months) happens once, in Rust; the UI sends the text the user typed and shows the message it gets back.
- Settings are saved field by field as the user changes them (as in the mockup, there is no Save button). A failed check comes back as data (`SettingsSaveResult.error`, naming the field), not as a command failure.
- The UI adds one store per screen concern (`ProjectsStore`, `TagsStore`, `SettingsStore`, `MonthOverrideStore`) over new Tauri services, two shared controls (`TextField`, `MonthPicker`) and the two screens. The dev mock backend learns every new command.

**Tech Stack:** as plan 2 (Rust 1.98.1, Tauri 2.13.1, ts-rs 12, Svelte 5.61 runes, Vite 8, Vitest 5 + Testing Library). No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 5, 6.6, 7.1, 7.2, 7.3, 7.5, 7.6 and 11 apply. Visual source of truth: `docs/mockup/app.dc.html` (`PROJECTS`, `SETTINGS` and `PROJECT DIALOG` blocks; logic in `projectVals()`, `settingsVals()`, `dialogVals()`, `payFor()`).

**Plan series:** plan 3 of 9. Out of scope here:
- Reports, and the Reports "Required" tile with its inline "Edit" override link (spec 7.6, second bullet): plan 4. The `salary_preview` service already takes a `Period`, so plan 4 only passes the Reports period instead of last month.
- What the tracking switches *do* (idle prompt, reminder, long-timer warning, top-bar title) and the mockup's "Preview the idle prompt" button: plan 7. This plan only stores the switches and their values.
- Clockify import and JSON backup/restore: plan 8. The Data card shows both buttons disabled.
- The mockup's "Reset demo data" button is mockup-only and is not built.

## Global Constraints

- **All plan 1 and plan 2 Global Constraints still apply** (toolchain 1.98.1, exact pins, no floating point for money or durations in Rust, `H:MM` durations, entry minutes rounded half up, an entry belongs to the local date it starts on, no native `<select>`/date/time controls, Svelte 5 runes, callback props `on<event>`, stores expose `Readable`s, snake_case command arguments, ts-rs export with `TS_RS_LARGE_INT = "number"`, generated files committed and never hand-edited).
- **Memory-limited machine** (hard rule):
  - Rust: one test file per command, `cargo test -p <crate> --test <file> -- --test-threads=1`. `.cargo/config.toml` keeps `jobs = 2`.
  - UI, from the repo root: `npx vitest run --config ui/vite.config.ts <one-test-file> --no-file-parallelism`.
  - Never a whole suite; CI runs the suites. Run `free -m` before the first Tauri compile of a session and stop under 3 GB available.
- **Clean code** (hard rule): one responsibility per file; Rust types in `types/`, constants in `constants/`, logic in `impl` blocks (no free functions); TypeScript types in `types/`, constants in `constants/`, helpers as class methods; no duplicated logic.
- **Pay is one current set of values** (spec 5): one amount and one currency; switching currency relabels only, never converts. Only required hours differ per month.
- **Required hours:** default `1..=744` whole hours; a month override `0..=744` whole hours (the store's existing range; 0 is a month with nothing required).
- **Copy** (exact; mockup unless marked *plan*):
  - Toasts: `Project created`, `Project saved`, `Project archived`, `Project restored`, `Project deleted`, `Tag added`, `Tag deleted`, *plan* `Tag “{name}” already exists`, *plan* `Something went wrong. Try again.`
  - Delete refused: `It has time entries. Archive it instead.`
  - Duplicate name (*plan*, replaces plan 2's lowercase text): `The name “{name}” is already taken`
  - Project dialog: titles `New project` / `Edit project`; `Name` (placeholder `Project name`); `Color` (swatch labels `Color #4C8DFF`); `Estimate (hours, 0 = none)`; `Billable by default`; `Save project`; `Cancel`.
  - Projects screen: `Projects`, tabs `Projects` / `Tags`, `Show archived`, `+ New project`; columns `Name` 30%, `This month` 13% (right-aligned), `Estimate` 21%, `Billable` 10%, `Actions` 26% (right-aligned); `archived`; `No estimate`; `{h} of {e} h, all time`; `Yes` / `No`; `Edit`; `Archive` / `Restore`; `Delete project`. *plan* empty: `No projects yet. Create one with + New project.`
  - Tags tab: placeholder `New tag`, aria `New tag name`, `+ Add tag`, delete aria `Delete tag {name}`. *plan* empty: `No tags yet.`
  - Settings Pay: `Pay`, `Reports and every export use these to work out your salary.`, `I am paid by` (`Monthly salary` / `Hourly rate`), `Currency` (`USD $` / `EUR €` / `IRT (Toman)`), `Monthly salary ({CUR})` / `Hourly rate ({CUR})`, `Required hours per month`, `Overtime is paid at` (`1× normal` / `1.25×` / `1.5×` / `2×` / `Not paid`), `Deduct missing hours when I work less than required` (monthly only), `Round each entry in reports to` (`Off` / `5 min` / `15 min` / `30 min`).
  - Overrides (*plan*, spec 7.6): `Months with different hours`, `These months use their own required hours instead of the default.`, columns `Month` / `Required hours`, remove aria `Remove {Nov 2026}`, `Add month`, `Add`, `Cancel`.
  - Report header: `Report header`, `Your name`, `Manager`.
  - Preview: `Preview · {period}`, `Worked / required`, `Effective hourly rate`, the regular label, `Overtime {H:MM} × {factor}`, `Salary`; *plan* footnote `Uses last month.`
  - Tracking: `Tracking`, `Ask about idle time after {n} min away`, `Remind me to start at {HH:MM} on workdays`, `Warn when a timer runs over {n} h`, `Show the running timer in the top bar`; field arias `Idle minutes`, `Reminder time`, `Long timer hours`.
  - Theme (*plan*, spec 7.5): `Theme`, `System` / `Dark` / `Light`.
  - Data: `Data`, `Database`, `Import from Clockify (CSV)…`, `Back up (JSON)`; *plan* note `Import and backup come in a later version.`
- **Validation messages** (*plan*; one place each, shown under the field):
  - amount not a number: `Enter a number like 2600 or 18.50`; negative: `Enter an amount of 0 or more`; more than 4 decimals: `Use at most 4 decimal places`; above `MAX_AMOUNT`: `Enter at most 1000000000000`
  - required hours: `Enter whole hours from 1 to 744`; override hours: `Enter whole hours from 0 to 744`; override month: `Pick a month`
  - idle minutes: `Enter at least 1 minute`; long-timer hours: `Enter at least 1 hour`; reminder: `Use a time like 09:30`
  - project estimate: `Enter the estimate as whole hours, 0 for none` (whole hours `0..=100000`); project color: `Pick a color`
  - Pay labels (mockup `payFor`): regular `Salary for hours worked (up to required)` (monthly, deduct on), `Salary for the period` (monthly, deduct off), `Regular pay` (hourly); overtime factor `1×`, `1.25×`, `1.5×`, `2×`, `unpaid`.

## Review Focus

1. **Two settings changes in quick succession** (flip a switch, then type an amount before the first save returns): both must be stored, and the UI must never flash back to an older value. Test in Task 10.
2. **A rejected value must not block the rest of the form:** after `2,600` is refused for the amount, the field keeps the typed text and its message, and a later change to another field still saves (on top of the last *saved* amount). Test in Task 10; Rust refusal in Task 4.
3. **Saving pay settings must not undo the sidebar theme toggle** (the form carries no theme; the service keeps the stored one). Test in Task 4.
4. **This-month hours near midnight in a non-UTC zone:** an entry at 21:00 UTC on Oct 31 belongs to Nov 1 in UTC+3:30 and counts in November's column; one at 21:00 UTC on Nov 30 does not. Test in Task 2.
5. **Renaming, recoloring, archiving a project or deleting a tag while the tracker has entries:** the tracker's pickers and recent list must show the change without restarting (the stores call `onchange`, which reloads the catalog and the tracker). Tests in Tasks 8 and 9.

---

## File structure

```
crates/tallyhour-core/
  src/types/settings_issue.rs        SettingsField, SettingsIssue            (new)
  src/types/settings.rs              validate() returns field issues; TS derives on PayMode/Currency/Overtime/Rounding
  src/types/currency.rs              TS derive
  src/types/error.rs                 InvalidSettings(SettingsIssue)
  src/pay_labels.rs                  PayLabels                                (new)
  src/constants/mod.rs               settings messages, pay labels
  tests/settings.rs  tests/pay_labels.rs
crates/tallyhour-store/
  src/repos/entries.rs               + minutes_by_project
  src/repos/projects.rs              + get
  src/repos/tags.rs                  + entry_counts
  tests/entries.rs  tests/projects_tags.rs
src-tauri/src/
  constants/mod.rs                   + messages, MAX_ESTIMATE_HOURS
  errors/app_error.rs                copy for DuplicateName/ProjectHasEntries; bare InvalidSettings message
  app/app_state.rs                   + db_path
  app/command_registry.rs            + 16 commands
  services/input_rules.rs            InputRules (trimmed names, whole numbers, hex colors)
  services/project_palette.rs        ProjectPalette (next color; shared with quick create)
  services/entries_in_period.rs      EntriesInPeriod (finished entries by local date; week_total uses it)
  services/project_hours.rs          ProjectHours (month and all-time minutes per project)
  services/project_service.rs  tag_service.rs  settings_service.rs  settings_form_parser.rs
  services/month_override_service.rs  salary_preview_service.rs
  services/catalog_service.rs  entry_service.rs   (refactored onto the shared helpers)
  views/project_row_mapper.rs  settings_form_mapper.rs  salary_preview_mapper.rs
  types/project_row_view.rs  projects_page.rs  project_input.rs  tag_row_view.rs
  types/settings_form.rs  field_error.rs  settings_save_result.rs  month_override_view.rs  salary_preview.rs
  commands/projects.rs  tags.rs  month_overrides.rs  salary.rs  settings.rs (extended)
src-tauri/tests/
  project_service.rs  tag_service.rs  settings_service.rs  month_override_service.rs  salary_preview.rs
  catalog_service.rs  app_error.rs  ipc.rs  support/mod.rs   (extended)
ui/src/
  types/generated/*.ts               new ts-rs output
  types/api.ts                       + ProjectsApi, TagsApi, SettingsApi, MonthOverrideApi, CommandName
  types/projects.ts  types/settings.ts  types/calendar.ts (+ YearMonthParts)
  constants/commands.ts  errors.ts  messages.ts  projects.ts  settings.ts
  services/ProjectsService.ts  TagsService.ts  SettingsService.ts  MonthOverrideService.ts
  services/MonthText.ts  ProjectDraft.ts  TauriBridge.ts (CommandName)
  stores/ErrorReporter.ts (generic message for database/io/internal; attempt())
  stores/ProjectsStore.ts  TagsStore.ts  SettingsStore.ts  MonthOverrideStore.ts  ThemeStore.ts (+ choice, choose)
  components/TextField.svelte  MonthPicker.svelte  ProgressBar.svelte (+ color)
  screens/projects/ProjectsScreen.svelte  ProjectsTable.svelte  ProjectDialog.svelte  ColorSwatches.svelte  TagsPanel.svelte
  screens/settings/SettingsScreen.svelte  PayCard.svelte  MonthOverrides.svelte  ReportHeaderCard.svelte
  screens/settings/PreviewCard.svelte  TrackingCard.svelte  ThemeCard.svelte  DataCard.svelte
  layout/AppShell.svelte (+ projects, settings snippets)  App.svelte
  screens/tracker/EntryRow.svelte    root class renamed (plan-2 deferred minor)
  dev/MockDb.ts  MockSeed.ts  MockBackend.ts  MockProjects.ts  MockTags.ts  MockSettings.ts  MockOverrides.ts  MockPay.ts
  test/IpcRecorder.ts                shared mockIPC recorder (plan-2 deferred minor)
  **/__tests__/*.test.ts, stores/__tests__/support/Fake{Projects,Tags,Settings,MonthOverride}Api.ts
.superpowers/sdd/2026-12-13-tallyhour-03-projects-and-settings/*.png   screenshots (Task 13)
```

**Plan-2 deferred minors folded in:**
- raw database/io/internal text reaching toasts (Task 6);
- thin `AppError` mapping tests (Task 2);
- palette wrap with archived projects untested (Task 2);
- `create_tag` Unicode-vs-NOCASE comment (Task 3);
- `ThemeService` test living in `CatalogService.test.ts`, the duplicated mockIPC recorder, and an untyped `invoke` command name (Task 6);
- `EntryRow`'s `.row` colliding with the global `.row` (Task 9);
- a thin `MockBackend` test (Task 12).

---

### Task 1: Core and store additions

**Files:**
- Create: `crates/tallyhour-core/src/types/settings_issue.rs`, `crates/tallyhour-core/src/pay_labels.rs`, `crates/tallyhour-core/tests/pay_labels.rs`
- Modify: `crates/tallyhour-core/src/types/{settings,currency,error,mod}.rs`, `src/lib.rs`, `src/constants/mod.rs`
- Modify: `crates/tallyhour-store/src/repos/{entries,projects,tags}.rs`
- Test: `crates/tallyhour-core/tests/settings.rs`, `crates/tallyhour-store/tests/entries.rs`, `crates/tallyhour-store/tests/projects_tags.rs`

**Interfaces:**
- Produces (core):
  - `enum SettingsField { Amount, RequiredHours, IdleMinutes, LongTimerHours, ReminderTime }` — `Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize`, `#[serde(rename_all = "snake_case")]`, `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]`. Its TS form (`"amount" | "required_hours" | …`) matches the `SettingsForm` keys of Task 4.
  - `struct SettingsIssue { pub field: SettingsField, pub message: String }` (`Debug, Clone, PartialEq, Eq`).
  - `CoreError::InvalidSettings(SettingsIssue)`, displayed as `invalid settings: {message}`.
  - `Settings::validate` returns the first issue, with the Global Constraints messages (constants `SETTINGS_AMOUNT_NEGATIVE`, `SETTINGS_AMOUNT_DECIMALS`, `SETTINGS_AMOUNT_TOO_LARGE`, `SETTINGS_REQUIRED_HOURS_RANGE`, `SETTINGS_IDLE_MINUTES_MIN`, `SETTINGS_LONG_TIMER_HOURS_MIN`).
  - `PayMode`, `Currency`, `Overtime`, `Rounding` gain the same `cfg_attr` TS derive as `ThemeChoice`.
  - `PayLabels::regular(mode: PayMode, deduct_missing: bool) -> &'static str` and `PayLabels::overtime_factor(overtime: Overtime) -> &'static str` (`pay_labels.rs`; constants in `constants/mod.rs`). Plans 4 and 5 reuse them for the statement.
- Produces (store):
  - `EntryRepo::minutes_by_project(&self) -> Result<HashMap<ProjectId, i64>, StoreError>`: finished entries with a project; each entry rounded half up before summing, in SQL: `SUM((end_utc - start_utc + 30000) / 60000) … WHERE end_utc IS NOT NULL AND project_id IS NOT NULL GROUP BY project_id`.
  - `ProjectRepo::get(&self, id: ProjectId) -> Result<Project, StoreError>` (`NotFound` when absent).
  - `TagRepo::entry_counts(&self) -> Result<HashMap<TagId, i64>, StoreError>`: `SELECT tag_id, COUNT(*) FROM entry_tags GROUP BY tag_id`.

- [ ] **Step 1: Write the failing tests.**

```rust
// core tests/settings.rs — replace the bare is_err() checks with field + message
fn issue(field: SettingsField, message: &str) -> Result<(), CoreError> {
    Err(CoreError::InvalidSettings(SettingsIssue { field, message: message.to_string() }))
}
#[test]
fn issues_name_the_field_and_use_user_copy() {
    assert_eq!(with_hours(0).validate(), issue(SettingsField::RequiredHours, "Enter whole hours from 1 to 744"));
    assert_eq!(with_amount(dec!(-1)).validate(), issue(SettingsField::Amount, "Enter an amount of 0 or more"));
    assert_eq!(with_amount(dec!(10.12345)).validate(), issue(SettingsField::Amount, "Use at most 4 decimal places"));
    assert_eq!(with_amount(MAX_AMOUNT + dec!(1)).validate(), issue(SettingsField::Amount, "Enter at most 1000000000000"));
    // idle_minutes 0 -> IdleMinutes "Enter at least 1 minute"; long_timer_hours 0 -> LongTimerHours "Enter at least 1 hour"
}

// core tests/pay_labels.rs
#[test]
fn regular_and_overtime_labels_match_the_mockup() {
    assert_eq!(PayLabels::regular(PayMode::Monthly, true), "Salary for hours worked (up to required)");
    assert_eq!(PayLabels::regular(PayMode::Monthly, false), "Salary for the period");
    assert_eq!(PayLabels::regular(PayMode::Hourly, true), "Regular pay");
    let all = [Overtime::X1, Overtime::X1_25, Overtime::X1_5, Overtime::X2, Overtime::Unpaid];
    assert_eq!(all.map(PayLabels::overtime_factor), ["1×", "1.25×", "1.5×", "2×", "unpaid"]);
}

// store tests/entries.rs
#[test]
fn minutes_by_project_rounds_each_entry_and_skips_running_and_unassigned() {
    // project 1: 90 min 29 s (-> 90) and 30 s (-> 1); project 1 running entry; an entry with no project
    assert_eq!(repo.minutes_by_project().unwrap().get(&ProjectId(1)), Some(&91));
    assert_eq!(repo.minutes_by_project().unwrap().len(), 1);
}

// store tests/projects_tags.rs
#[test]
fn get_returns_the_project_or_not_found() { /* get(created.id) == created; get(ProjectId(99)) is Err(NotFound) */ }
#[test]
fn entry_counts_counts_tagged_entries() {
    // tag a on 2 entries, tag b on 1, tag c on none
    assert_eq!(counts.get(&a.id), Some(&2)); assert_eq!(counts.get(&b.id), Some(&1)); assert_eq!(counts.get(&c.id), None);
}
```

- [ ] **Step 2: Run them, one file at a time.** `cargo test -p tallyhour-core --test settings -- --test-threads=1`, then `--test pay_labels`, then `cargo test -p tallyhour-store --test entries -- --test-threads=1` and `--test projects_tags`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, `validate`, `PayLabels` and the three repo methods. Keep `report_builder.rs`'s `Err(CoreError::InvalidSettings(_))` match compiling.
- [ ] **Step 4: Run the four files again.** Expected: PASS. Also run `cargo test -p tallyhour-core --test report_builder -- --test-threads=1` (it matches the changed variant). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(core,store): field-level settings issues, pay labels, project minutes and tag counts"`

---

### Task 2: Project service

Also folds in plan-2 minors: thin `AppError` mapping tests, and the untested palette wrap with archived projects.

**Files:**
- Create: `src-tauri/src/services/{input_rules,project_palette,entries_in_period,project_hours,project_service}.rs`, `src-tauri/src/views/project_row_mapper.rs`, `src-tauri/src/types/{project_row_view,projects_page,project_input}.rs`
- Modify: `src-tauri/src/services/{mod,catalog_service,entry_service}.rs`, `src-tauri/src/views/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/constants/mod.rs`, `src-tauri/src/errors/app_error.rs`, `ui/src/dev/MockError.ts` (duplicate text)
- Test: `src-tauri/tests/project_service.rs`, `src-tauri/tests/catalog_service.rs`, `src-tauri/tests/app_error.rs`

**Interfaces:**
- Consumes: Task 1 `ProjectRepo::get`, `EntryRepo::minutes_by_project`; plan 2 `PeriodRange::utc_bounds`, `EntryRepo::list_between`, `DurationFormat::hm`, `PROJECT_PALETTE`, `EMPTY_PROJECT_NAME`.
- Produces:
  - **Types** (all `Serialize, Deserialize, TS, #[ts(export)]`):
    - `ProjectRowView { id: i64, name: String, color: String, billable_default: bool, archived: bool, estimate_hours: Option<i64>, month_minutes: i64, month_label: String, estimate_percent: Option<u32>, estimate_label: Option<String> }`
    - `ProjectsPage { rows: Vec<ProjectRowView>, palette: Vec<String>, next_color: String }` — the UI's only source for the swatches and the new-project color.
    - `ProjectInput { name: String, color: String, billable_default: bool, estimate_hours: String }` — the estimate is the typed text.
  - **`InputRules`** (pure, `impl` only):
    - `trimmed(text: &str) -> Option<&str>` (`None` when empty after trimming);
    - `whole_number(text: &str, range: RangeInclusive<u32>) -> Option<u32>` (trims; digits only; in range);
    - `hex_color(text: &str) -> bool` (`#` and 6 hex digits).
    `CatalogService` drops its private `required` and uses `InputRules::trimmed`.
  - **`ProjectPalette::next(db: &Database) -> Result<&'static str, AppError>`** = `PROJECT_PALETTE[count of all projects, archived included, % 8]`. `CatalogService::create_project` uses it.
  - **`EntriesInPeriod::finished(db: &Database, zone: &dyn LocalZone, period: &Period) -> Result<Vec<TimeEntry>, AppError>`**: finished entries whose local start date is inside `period`. `EntryService::week_total` is rewritten on it (no behavior change).
  - **`ProjectHours`**: `month(db, zone, month: YearMonth) -> Result<HashMap<ProjectId, i64>, AppError>` (sums `TimeEntry::minutes` of `EntriesInPeriod::finished` for the month); `all_time(db) -> Result<HashMap<ProjectId, i64>, AppError>` (delegates to the repo).
  - **`ProjectRowMapper::row(project: &Project, month_minutes: i64, total_minutes: i64) -> ProjectRowView`**:
    - `month_label = DurationFormat::hm(month_minutes)`;
    - with an estimate `e` minutes: `estimate_percent = min(100, total × 100 / e)` (integer floor), `estimate_label = "{(total + 30) / 60} of {e / 60} h, all time"`; without one, both `None`.
  - **`ProjectService<'a>::new(db: &'a Database, zone: &'a dyn LocalZone)`**:
    - `page(&self, include_archived: bool, today: NaiveDate) -> Result<ProjectsPage, AppError>` (rows in the repo's name order);
    - `add(&self, input: &ProjectInput) -> Result<ProjectView, AppError>`;
    - `edit(&self, id: i64, input: &ProjectInput) -> Result<ProjectView, AppError>` (keeps `archived`);
    - `set_archived(&self, id: i64, archived: bool) -> Result<ProjectView, AppError>`;
    - `delete(&self, id: i64) -> Result<(), AppError>`.
    - Input rules: name trimmed, empty → `InvalidInput(EMPTY_PROJECT_NAME)`; color fails `hex_color` → `InvalidInput("Pick a color")`; estimate `whole_number(text, 0..=MAX_ESTIMATE_HOURS)` with `MAX_ESTIMATE_HOURS = 100_000`, `0` → `None`, else `Some(h × 60)`; failure → `InvalidInput("Enter the estimate as whole hours, 0 for none")`. Messages are constants.
  - **`AppError` copy:** `DuplicateName(n)` displays `The name “{n}” is already taken`; `ProjectHasEntries` displays `It has time entries. Archive it instead.`; `CoreError::InvalidSettings(issue)` maps to `InvalidInput(issue.message)` (bare message). Update `ui/src/dev/MockError.ts`'s duplicate text to match.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/project_service.rs — zone FixedOffsetZone::new(210), today d(2026, 11, 15)
#[test]
fn page_counts_this_month_by_local_date_and_shows_estimate_progress() {
    // project "Platform API" estimate "400"; entries of project 1:
    //   utc(2026,10,31,21,0) 60 min (local Nov 1), utc(2026,11,30,21,0) 60 min (local Dec 1),
    //   utc(2026,10,10,8,0) 8925 min
    let row = &svc.page(false, d(2026, 11, 15)).unwrap().rows[0];
    assert_eq!((row.month_minutes, row.month_label.as_str()), (60, "1:00"));
    assert_eq!(row.estimate_hours, Some(400));
    assert_eq!(row.estimate_percent, Some(37));
    assert_eq!(row.estimate_label.as_deref(), Some("151 of 400 h, all time"));
}
#[test]
fn add_trims_and_validates_input() {
    assert_eq!(svc.add(&input("  Ops ", "#2BB3A3", "0")).unwrap().name, "Ops");
    assert!(matches!(svc.add(&input("X", "red", "0")), Err(AppError::InvalidInput(m)) if m == "Pick a color"));
    assert!(matches!(svc.add(&input("Y", "#2BB3A3", "1.5")), Err(AppError::InvalidInput(m)) if m == "Enter the estimate as whole hours, 0 for none"));
    assert!(matches!(svc.add(&input(" ", "#2BB3A3", "0")), Err(AppError::InvalidInput(m)) if m == "Give the project a name"));
    assert!(matches!(svc.add(&input("ops", "#2BB3A3", "0")), Err(AppError::DuplicateName(_))));
    assert_eq!(svc.page(true, today).unwrap().rows[0].estimate_hours, None); // "0" = none
}
#[test]
fn edit_renames_and_keeps_archived() { /* archive, edit name "Ops 2" estimate "12" -> view.archived true, row estimate_hours Some(12) */ }
#[test]
fn archived_rows_only_with_the_switch_and_restore_works() {
    // set_archived(id, true): page(false).rows empty, page(true).rows[0].archived; set_archived(id, false) -> archived false
}
#[test]
fn delete_is_refused_while_entries_exist() {
    assert_eq!(svc.delete(with_entries).unwrap_err(), AppError::ProjectHasEntries);
    svc.delete(empty).unwrap();
    assert_eq!(svc.delete(empty).unwrap_err(), AppError::NotFound);
}
#[test]
fn page_offers_the_palette_and_the_next_color() {
    let page = svc.page(true, today).unwrap();
    assert_eq!(page.palette.len(), 8);
    assert_eq!(page.next_color, "#4C8DFF"); // empty database
}

// tests/catalog_service.rs (plan-2 minor)
#[test]
fn palette_counts_archived_projects_and_wraps() {
    // quick-create 8 projects, archive the third; 8 projects exist, so the 9th gets PROJECT_PALETTE[8 % 8]
    assert_eq!(ninth.color, "#4C8DFF");
    assert_eq!(svc.create_project("Tenth").unwrap().color, "#F28C38");
}

// tests/app_error.rs (plan-2 minor)
#[test]
fn messages_shown_to_the_user() {
    assert_eq!(AppError::ProjectHasEntries.to_string(), "It has time entries. Archive it instead.");
    assert_eq!(AppError::DuplicateName("Ops".into()).to_string(), "The name “Ops” is already taken");
    let issue = SettingsIssue { field: SettingsField::Amount, message: "Use at most 4 decimal places".into() };
    assert_eq!(AppError::from(CoreError::InvalidSettings(issue)), AppError::InvalidInput("Use at most 4 decimal places".into()));
    assert_eq!(AppError::from(StoreError::ProjectHasEntries(3)).code(), "project_has_entries");
    assert_eq!(AppError::from(StoreError::DuplicateName("a".into())).code(), "duplicate_name");
}
```

  `support::input(name, color, estimate) -> ProjectInput` is added to `tests/support/mod.rs` (billable true).
- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test project_service -- --test-threads=1`, then `--test catalog_service`, then `--test app_error`. Expected: compile errors / FAIL.
- [ ] **Step 3: Implement** the types, `InputRules`, `ProjectPalette`, `EntriesInPeriod`, `ProjectHours`, `ProjectRowMapper` and `ProjectService`. Refactor `CatalogService` and `EntryService::week_total` onto the shared helpers. Update the `AppError` messages.
- [ ] **Step 4: Run the three files again, then `--test entry_service`** (`week_total` refactor). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): project service with month hours and estimate progress"`

---

### Task 3: Tag service and the project and tag commands

**Files:**
- Create: `src-tauri/src/services/tag_service.rs`, `src-tauri/src/types/tag_row_view.rs`, `src-tauri/src/commands/{projects,tags}.rs`
- Modify: `src-tauri/src/services/{mod,catalog_service}.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/app/command_registry.rs`, `src-tauri/tests/support/mod.rs`
- Test: `src-tauri/tests/tag_service.rs`, `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Task 1 `TagRepo::entry_counts`; Task 2 `ProjectService`, `ProjectsPage`, `ProjectInput`.
- Produces:
  - `TagRowView { id: i64, name: String, entry_count: i64 }` (TS export).
  - `TagService<'a>::new(db)`: `rows(&self) -> Result<Vec<TagRowView>, AppError>` (repo order, missing count = 0); `delete(&self, id: i64) -> Result<(), AppError>`. Tags are created with plan 2's `create_tag`.
  - Add a comment on `CatalogService::create_tag` (plan-2 minor): Rust's `to_lowercase` folds Unicode case while SQLite `NOCASE` folds only ASCII, so the lookup is the stricter check and the UNIQUE index can never fire first for an ASCII-case duplicate.
  - **Commands** (same pattern as plan 2: `state.with_db(|db| Service::new(..).method(..))`; zone `SystemZone`; today from `Now::system().today`):

| File | Command (args) → result |
|---|---|
| `projects.rs` | `get_projects_page(include_archived: bool)` → `ProjectsPage`; `add_project(input: ProjectInput)` → `ProjectView`; `edit_project(id: i64, input: ProjectInput)` → `ProjectView`; `set_project_archived(id: i64, archived: bool)` → `ProjectView`; `delete_project(id: i64)` → `()` |
| `tags.rs` | `list_tag_rows()` → `Vec<TagRowView>`; `delete_tag(id: i64)` → `()` |

  - `support::Ipc::call_error(&self, cmd: &str, body: Value) -> AppErrorPayload` panics on success (counterpart of `call`).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/tag_service.rs
#[test]
fn rows_carry_entry_counts_and_delete_keeps_entries() {
    // tags "backend" (2 entries), "team" (0)
    let rows = svc.rows().unwrap();
    assert_eq!(rows.iter().map(|r| (r.name.as_str(), r.entry_count)).collect::<Vec<_>>(), [("backend", 2), ("team", 0)]);
    svc.delete(backend_id).unwrap();
    assert!(EntryRepo::new(&db).get(first_entry).unwrap().tag_ids.is_empty());
    assert_eq!(svc.delete(backend_id).unwrap_err(), AppError::NotFound);
}

// tests/ipc.rs
#[test]
fn project_and_tag_commands_round_trip() {
    let ipc = Ipc::open(&paths);
    let input = json!({ "name": "Ops", "color": "#2BB3A3", "billable_default": false, "estimate_hours": "40" });
    let made: ProjectView = ipc.call("add_project", json!({ "input": input }));
    let _: EntryView = ipc.call("create_entry", json!({ "fields": { "description": "x", "project_id": made.id, "tag_ids": [], "billable": false }, "span": { "date": "2026-11-02", "from": "09:00", "to": "10:00" } }));
    let refused = ipc.call_error("delete_project", json!({ "id": made.id }));
    assert_eq!((refused.code.as_str(), refused.message.as_str()), ("project_has_entries", "It has time entries. Archive it instead."));
    let archived: ProjectView = ipc.call("set_project_archived", json!({ "id": made.id, "archived": true }));
    assert!(archived.archived);
    let page: ProjectsPage = ipc.call("get_projects_page", json!({ "include_archived": true }));
    assert_eq!(page.rows[0].estimate_hours, Some(40));
    let tag: TagView = ipc.call("create_tag", json!({ "name": "team" }));
    let _: () = ipc.call("delete_tag", json!({ "id": tag.id }));
    let rows: Vec<TagRowView> = ipc.call("list_tag_rows", json!({}));
    assert!(rows.is_empty());
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test tag_service -- --test-threads=1`, then `--test ipc`. Expected: compile errors.
- [ ] **Step 3: Implement** `TagService`, the two command files and the registry entries.
- [ ] **Step 4: Run both again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): tag rows, project and tag commands"`

---

### Task 4: Settings service and commands

**Files:**
- Create: `src-tauri/src/types/{settings_form,field_error,settings_save_result}.rs`, `src-tauri/src/views/settings_form_mapper.rs`, `src-tauri/src/services/{settings_form_parser,settings_service}.rs`
- Modify: `src-tauri/src/commands/settings.rs`, `src-tauri/src/app/{app_state,command_registry}.rs`, `src-tauri/src/constants/mod.rs`, the `mod.rs` files
- Test: `src-tauri/tests/settings_service.rs`, `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Task 1 `SettingsField`, `SettingsIssue`, `Settings::validate`; store `SettingsRepo::{load, save}`.
- Produces:
  - **`SettingsForm`** (TS export; used both ways):
    - `pay_mode: PayMode`, `currency: Currency`, `amount: String`, `required_hours: String`, `overtime: Overtime`, `deduct_missing: bool`, `rounding: Rounding`;
    - `your_name: String`, `manager_name: String`;
    - `idle_prompt: bool`, `idle_minutes: String`, `start_reminder: bool`, `reminder_time: String`, `long_timer_warning: bool`, `long_timer_hours: String`, `show_in_top_bar: bool`.
    - No theme: the theme has its own commands, so saving the form can never undo the sidebar toggle.
  - `FieldError { field: SettingsField, message: String }`; `SettingsSaveResult { form: SettingsForm, error: Option<FieldError> }` (TS export).
  - **`SettingsFormMapper::form(settings: &Settings) -> SettingsForm`**: amount `settings.amount.normalize().to_string()` (`2600`, `18.5`), numbers as decimal text, reminder as `%H:%M`.
  - **`SettingsFormParser::apply(form: &SettingsForm, base: &Settings) -> Result<Settings, SettingsIssue>`**: starts from `base` (keeps `theme`); trims names; parses each text field, then runs `Settings::validate`:
    - amount: `Decimal::from_str(trimmed)`; failure → `Amount` / `Enter a number like 2600 or 18.50`;
    - required hours: `InputRules::whole_number(text, 0..=u32::MAX)`; failure → `RequiredHours` / the core `SETTINGS_REQUIRED_HOURS_RANGE` message (range checked by `validate`);
    - idle minutes / long-timer hours: same, with the core idle / long-timer messages;
    - reminder: exactly 5 characters parsed with `TIME_FORMAT`; failure → `ReminderTime` / `Use a time like 09:30`.
  - **`SettingsService<'a>::new(db)`**: `form(&self) -> Result<SettingsForm, AppError>`; `save(&self, form: &SettingsForm) -> Result<SettingsSaveResult, AppError>`. On an issue, nothing is written and the result carries the *stored* form plus the error. On success, the result carries the stored, normalized form.
  - `AppState::open` keeps `db_path: PathBuf`; `AppState::db_path(&self) -> &Path`.
  - **Commands** in `settings.rs`:
    - `get_settings()` → `SettingsForm`;
    - `save_settings(form: SettingsForm)` → `SettingsSaveResult`;
    - `get_database_path()` → `String` (`state.db_path().display().to_string()`; no database lock).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/settings_service.rs
#[test]
fn defaults_come_back_as_form_text() {
    let form = SettingsService::new(&db).form().unwrap();
    assert_eq!((form.amount.as_str(), form.required_hours.as_str(), form.reminder_time.as_str()), ("0", "145", "09:30"));
    assert_eq!((form.idle_minutes.as_str(), form.long_timer_hours.as_str()), ("10", "10"));
}
#[test]
fn a_valid_form_is_saved_and_normalized() {
    let mut form = svc.form().unwrap();
    form.amount = " 2600.50 ".into(); form.required_hours = "150".into(); form.your_name = "  Sam ".into();
    let saved = svc.save(&form).unwrap();
    assert_eq!(saved.error, None);
    assert_eq!((saved.form.amount.as_str(), saved.form.your_name.as_str()), ("2600.5", "Sam"));
    assert_eq!(SettingsRepo::new(&db).load().unwrap().required_hours_default, 150);
}
#[test]
fn bad_text_names_the_field_and_saves_nothing() {
    for (patch, field, message) in [
        (("amount", "2,600"), SettingsField::Amount, "Enter a number like 2600 or 18.50"),
        (("amount", "-1"), SettingsField::Amount, "Enter an amount of 0 or more"),
        (("required_hours", "0"), SettingsField::RequiredHours, "Enter whole hours from 1 to 744"),
        (("required_hours", "145.5"), SettingsField::RequiredHours, "Enter whole hours from 1 to 744"),
        (("idle_minutes", "abc"), SettingsField::IdleMinutes, "Enter at least 1 minute"),
        (("long_timer_hours", "0"), SettingsField::LongTimerHours, "Enter at least 1 hour"),
        (("reminder_time", "9:3"), SettingsField::ReminderTime, "Use a time like 09:30"),
    ] {
        let result = svc.save(&with(patch)).unwrap(); // with(): the stored form with one text field replaced
        assert_eq!(result.error, Some(FieldError { field, message: message.into() }));
        assert_eq!(result.form, svc.form().unwrap());
    }
    assert_eq!(SettingsRepo::new(&db).load().unwrap(), Settings::default());
}
#[test]
fn saving_the_form_keeps_the_theme() {
    ThemeService::new(&db).set_theme(ThemeChoice::Light).unwrap();
    svc.save(&svc.form().unwrap()).unwrap();
    assert_eq!(ThemeService::new(&db).theme().unwrap(), ThemeChoice::Light);
}

// tests/ipc.rs
#[test]
fn settings_commands_and_database_path() {
    let form: SettingsForm = ipc.call("get_settings", json!({}));
    let bad = json!({ "form": { /* form with required_hours "0" */ } });
    let result: SettingsSaveResult = ipc.call("save_settings", bad);
    assert_eq!(result.error.unwrap().field, SettingsField::RequiredHours);
    let path: String = ipc.call("get_database_path", json!({}));
    assert!(path.ends_with("tallyhour.db"));
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test settings_service -- --test-threads=1`, then `--test ipc`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, mapper, parser, service, `AppState::db_path` and the three commands, and register them.
- [ ] **Step 4: Run both again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): settings form with field errors, database path"`

---

### Task 5: Month overrides and the salary preview

**Files:**
- Create: `src-tauri/src/types/{month_override_view,salary_preview}.rs`, `src-tauri/src/services/{month_override_service,salary_preview_service}.rs`, `src-tauri/src/views/salary_preview_mapper.rs`, `src-tauri/src/commands/{month_overrides,salary}.rs`
- Modify: `src-tauri/src/constants/mod.rs`, `src-tauri/src/app/command_registry.rs`, the `mod.rs` files
- Test: `src-tauri/tests/month_override_service.rs`, `src-tauri/tests/salary_preview.rs`, `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: store `MonthOverrideRepo::{set, remove, list, required_hours}`, `EntryRepo::list_between`, `ProjectRepo::list(true)`, `TagRepo::list`, `SettingsRepo::load`; core `ReportBuilder::try_build`, `ReportInput`, `ReportFilter::default()`, `GroupBy::Project`, `PeriodPresets::resolve(PresetKind::LastMonth, today)`, `Period::label`, `MoneyFormat::format`, `DurationFormat::hm`, Task 1 `PayLabels`.
- Produces:
  - `MonthOverrideView { year_month: String, hours: u32 }` (TS export).
  - **`MonthOverrideService<'a>::new(db)`**:
    - `list(&self) -> Result<Vec<MonthOverrideView>, AppError>`, newest month first;
    - `set(&self, year_month: &str, hours: &str) -> Result<Vec<MonthOverrideView>, AppError>` upserts, then returns the new list;
    - `remove(&self, year_month: &str) -> Result<Vec<MonthOverrideView>, AppError>`.
    - A month that does not parse as `YearMonth` → `InvalidInput("Pick a month")`. Hours failing `InputRules::whole_number(text, 0..=MAX_REQUIRED_HOURS)` → `InvalidInput("Enter whole hours from 0 to 744")`.
  - **`SalaryPreview`** (TS export): `period_label`, `worked`, `required`, `hourly_rate`, `regular_label`, `regular_pay`, `overtime_hours`, `overtime_factor`, `overtime_pay`, `total`, all `String`.
  - **`SalaryPreviewService<'a>::new(db, zone)`**: `preview(&self, period: Period) -> Result<SalaryPreview, AppError>`. It builds the report with no filters from the period's entries (`PeriodRange::utc_bounds`), every project and tag, the stored settings and `MonthOverrideRepo::required_hours(settings.required_hours_default)`. So rounding, overrides and local dates follow the Reports rules exactly.
  - **`SalaryPreviewMapper::view(report: &Report, settings: &Settings) -> SalaryPreview`**:
    - worked = `hm(pay.worked_minutes)`; required = `hm(required_minutes rounded half up)`;
    - money via `MoneyFormat::format(_, currency)`;
    - `overtime_hours` = `hm(overtime_minutes rounded)`; labels from `PayLabels`.
  - **Commands:**
    - `list_month_overrides()`, `set_month_override(year_month: String, hours: String)`, `remove_month_override(year_month: String)`, each → `Vec<MonthOverrideView>`;
    - `salary_preview()` → `SalaryPreview` for `PeriodPresets::resolve(PresetKind::LastMonth, Now::system().today)` (decision: last month, the mockup's default Reports period; plan 4 adds the period argument).

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/month_override_service.rs
#[test]
fn set_upserts_and_lists_newest_first() {
    svc.set("2026-11", "120").unwrap();
    let list = svc.set("2026-12", "0").unwrap();
    assert_eq!(list, vec![view("2026-12", 0), view("2026-11", 120)]);
    assert_eq!(svc.set("2026-11", " 130 ").unwrap()[1].hours, 130);
    assert_eq!(svc.remove("2026-11").unwrap(), vec![view("2026-12", 0)]);
}
#[test]
fn bad_month_or_hours_are_refused() {
    assert_eq!(svc.set("2026-13", "10").unwrap_err(), AppError::InvalidInput("Pick a month".into()));
    for hours in ["745", "abc", "-1", "7.5", ""] {
        assert_eq!(svc.set("2026-11", hours).unwrap_err(), AppError::InvalidInput("Enter whole hours from 0 to 744".into()));
    }
}

// tests/salary_preview.rs — FixedOffsetZone::new(0); November 2026; one entry of 9045 min starting utc(2026,11,2,8,0)
#[test]
fn spec_example_november_at_2600() {
    // settings: monthly, USD, amount 2600, required 145, overtime X1, deduct on
    let p = svc.preview(Period::new(d(2026, 11, 1), d(2026, 11, 30)).unwrap()).unwrap();
    assert_eq!(p.period_label, "Nov 1 – Nov 30, 2026");
    assert_eq!((p.worked.as_str(), p.required.as_str()), ("150:45", "145:00"));
    assert_eq!((p.hourly_rate.as_str(), p.regular_pay.as_str()), ("$17.93", "$2,600.00"));
    assert_eq!(p.regular_label, "Salary for hours worked (up to required)");
    assert_eq!((p.overtime_hours.as_str(), p.overtime_factor.as_str(), p.overtime_pay.as_str()), ("5:45", "1×", "$103.10"));
    assert_eq!(p.total, "$2,703.10");
}
#[test]
fn a_month_override_changes_required_hours_and_rate() {
    MonthOverrideService::new(&db).set("2026-11", "120").unwrap();
    let p = svc.preview(november).unwrap();
    assert_eq!((p.required.as_str(), p.hourly_rate.as_str(), p.overtime_pay.as_str(), p.total.as_str()),
               ("120:00", "$21.67", "$666.25", "$3,266.25"));
}
#[test]
fn irt_relabels_without_converting() {
    // currency IRT, amount 2600: total "2,703 IRT" (no decimals, no conversion)
}
```

  Also add to `tests/ipc.rs`: `set_month_override` then `list_month_overrides` returns the month; `salary_preview` returns a `period_label` ending in the previous month's year.
- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test month_override_service -- --test-threads=1`, then `--test salary_preview`, then `--test ipc`. Expected: compile errors.
- [ ] **Step 3: Implement** the services, the mapper, the four commands and their registration.
- [ ] **Step 4: Run the three files again.** Expected: PASS.
- [ ] **Step 5: Regenerate and lint.** `pnpm types`, then `pnpm lint:rust`. Expected: new files in `ui/src/types/generated/`: `ProjectRowView`, `ProjectsPage`, `ProjectInput`, `TagRowView`, `SettingsForm`, `FieldError`, `SettingsSaveResult`, `SettingsField`, `PayMode`, `Currency`, `Overtime`, `Rounding`, `MonthOverrideView`, `SalaryPreview`. No `bigint`. Clippy and fmt clean.
- [ ] **Step 6: Commit.** `git commit -m "feat(app): month overrides and salary preview"`

---

### Task 6: UI bridge services and error reporting

Also folds in plan-2 minors:
- raw database/io/internal text reaching toasts;
- the `ThemeService` test living inside `CatalogService.test.ts`;
- the duplicated mockIPC recorder;
- the untyped command name.

**Files:**
- Create: `ui/src/services/{ProjectsService,TagsService,SettingsService,MonthOverrideService}.ts`, `ui/src/test/IpcRecorder.ts`
- Modify: `ui/src/constants/{commands,errors,messages}.ts`, `ui/src/types/api.ts`, `ui/src/services/TauriBridge.ts`, `ui/src/stores/ErrorReporter.ts`, `ui/src/services/__tests__/{CatalogService,TrackerService,TauriBridge}.test.ts`
- Test: `ui/src/services/__tests__/{ProjectsService,SettingsService,ThemeService}.test.ts`, `ui/src/stores/__tests__/ErrorReporter.test.ts`

**Interfaces:**
- Consumes: Tasks 3–5 command names and argument keys.
- Produces:
  - `COMMANDS` gains the 16 names: `getProjectsPage`, `addProject`, `editProject`, `setProjectArchived`, `deleteProject`, `listTagRows`, `deleteTag`, `getSettings`, `saveSettings`, `getDatabasePath`, `listMonthOverrides`, `setMonthOverride`, `removeMonthOverride`, `salaryPreview`. `types/api.ts` exports `type CommandName = (typeof COMMANDS)[keyof typeof COMMANDS]`, and `TauriBridge.invoke(command: CommandName, args?)` takes it. Tests that invoked made-up names use a real one.
  - **API interfaces** (`types/api.ts`):

```ts
export interface ProjectsApi {
  getPage(includeArchived: boolean): Promise<ProjectsPage>;
  add(input: ProjectInput): Promise<ProjectView>;
  edit(id: number, input: ProjectInput): Promise<ProjectView>;
  setArchived(id: number, archived: boolean): Promise<ProjectView>;
  remove(id: number): Promise<void>;
}
export interface TagsApi { listRows(): Promise<TagRowView[]>; remove(id: number): Promise<void>; }
export interface SettingsApi {
  getSettings(): Promise<SettingsForm>;
  saveSettings(form: SettingsForm): Promise<SettingsSaveResult>;
  salaryPreview(): Promise<SalaryPreview>;
  databasePath(): Promise<string>;
}
export interface MonthOverrideApi {
  list(): Promise<MonthOverrideView[]>;
  set(yearMonth: string, hours: string): Promise<MonthOverrideView[]>;
  remove(yearMonth: string): Promise<MonthOverrideView[]>;
}
```

  - Classes `ProjectsService`, `TagsService`, `SettingsService` and `MonthOverrideService` implement these with `TauriBridge.invoke`, using snake_case keys (`include_archived`, `input`, `id`, `archived`, `form`, `year_month`, `hours`).
  - **`IpcRecorder.start(reply: unknown = null): Array<[string, unknown]>`** installs `mockIPC` and records calls. The existing service tests switch to it, and the `ThemeService` cases move to `ThemeService.test.ts`.
  - **`ErrorReporter`:**
    - `run` shows `MESSAGES.somethingWrong` (`Something went wrong. Try again.`) for codes in `HIDDEN_ERROR_CODES = ["database", "io", "internal"]`, and `console.error`s the raw payload. Other codes still toast their message.
    - New `attempt<T>(action: () => Promise<T>, inlineCodes: readonly string[], oninline: (message: string) => void): Promise<T | null>`: a failure whose code is in `inlineCodes` goes to `oninline` (no toast); anything else goes through `run`'s handling.

- [ ] **Step 1: Write the failing tests.**

```ts
// ProjectsService.test.ts (SettingsService.test.ts follows the same shape for its 4 + MonthOverrideService's 3 + TagsService's 2)
it("sends snake_case keys", async () => {
  const calls = IpcRecorder.start();
  const s = new ProjectsService();
  await s.getPage(true); await s.add(input); await s.edit(3, input); await s.setArchived(3, true); await s.remove(3);
  expect(calls).toEqual([
    ["get_projects_page", { include_archived: true }], ["add_project", { input }],
    ["edit_project", { id: 3, input }], ["set_project_archived", { id: 3, archived: true }], ["delete_project", { id: 3 }],
  ]);
});

// ErrorReporter.test.ts — replaces the two verbatim cases
it("hides database, io and internal text behind a generic toast", async () => {
  await new ErrorReporter(toasts).run(() => Promise.reject({ code: "database", message: "locked" }));
  expect(get(toasts.current)?.text).toBe("Something went wrong. Try again.");
  await new ErrorReporter(toasts).run(() => Promise.reject(new Error("boom")));
  expect(get(toasts.current)?.text).toBe("Something went wrong. Try again.");
});
it("still toasts user-facing codes verbatim", async () => {
  await new ErrorReporter(toasts).run(() => Promise.reject({ code: "project_has_entries", message: "It has time entries. Archive it instead." }));
  expect(get(toasts.current)?.text).toBe("It has time entries. Archive it instead.");
});
it("attempt routes inline codes to the callback without a toast", async () => {
  const seen: string[] = [];
  const result = await new ErrorReporter(toasts).attempt(() => Promise.reject({ code: "duplicate_name", message: "taken" }), ["duplicate_name"], (m) => seen.push(m));
  expect(result).toBeNull(); expect(seen).toEqual(["taken"]); expect(get(toasts.current)).toBeNull();
});
```

- [ ] **Step 2: Run each file.** `npx vitest run --config ui/vite.config.ts ui/src/services/__tests__/ProjectsService.test.ts --no-file-parallelism` (then `SettingsService`, `ThemeService`, `ErrorReporter`). Expected: FAIL.
- [ ] **Step 3: Implement** them. Then re-run the four files plus `CatalogService.test.ts`, `TrackerService.test.ts` and `TauriBridge.test.ts`, one at a time. Expected: PASS.
- [ ] **Step 4: Commit.** `git commit -m "feat(ui): services for projects, tags, settings and overrides; hide internal errors"`

---

### Task 7: TextField, MonthPicker and a colored ProgressBar

**Files:**
- Create: `ui/src/components/TextField.svelte`, `ui/src/components/MonthPicker.svelte`, `ui/src/services/MonthText.ts`
- Modify: `ui/src/components/ProgressBar.svelte`, `ui/src/types/calendar.ts`
- Test: `ui/src/services/__tests__/MonthText.test.ts`, `ui/src/components/__tests__/{TextField,MonthPicker}.test.ts`

**Interfaces:**
- Consumes: plan 2 `Popover`, `IconButton` (`prev`/`next` icons), `MONTH_SHORT`, `MONTHS_PER_YEAR`, the `.lbl` style.
- Produces:
  - `type YearMonthParts = { year: number; month0: number }` (`types/calendar.ts`).
  - **`MonthText`** (the TS display twin of Rust's `YYYY-MM`, like `DateText`):
    - `static parse(text: string): YearMonthParts | null` — strict `YYYY-MM`, month 01–12;
    - `static format(parts: YearMonthParts): string`;
    - `static label(text: string): string` → `Nov 2026` (the text itself when unparseable);
    - `static of(date: Date): string`.
  - **`TextField.svelte`** props:
    - `{ id: string; label: string; value: string; error?: string | null; mono?: boolean; inputmode?: "text" | "numeric" | "decimal"; placeholder?: string; width?: string; labelHidden?: boolean; onchange: (value: string) => void }`.
    - It renders the `.lbl` label (or only `aria-label` when `labelHidden`), a text `<input>` and, when there is an error, `<span class="err" role="alert" id="{id}-error">` in `var(--danger)` at 12px.
    - It sets `aria-invalid` and `aria-describedby` and calls `onchange` on the input's `change` event (commit, not keystroke).
    - It keeps a local copy of the text: a new `value` from the parent replaces it only while the input is not focused.
  - **`MonthPicker.svelte`** props: `{ value: string; onpick: (yearMonth: string) => void; ariaLabel: string }`.
    - The trigger is a `.pk` button showing `MonthText.label(value)`.
    - The popover holds a year header (`prev` / `next` IconButtons labelled `Previous year` / `Next year`) and a 4 × 3 grid of `MONTH_SHORT` buttons; the selected month has `aria-pressed="true"` and the accent background.
    - Picking a month calls `onpick` and closes.
  - `ProgressBar` gains `color?: string`, which wins over `tone` (the estimate bar uses the project color, as in the mockup).

- [ ] **Step 1: Write the failing tests.**

```ts
// MonthText.test.ts
it("parses strict YYYY-MM only", () => {
  expect(MonthText.parse("2026-11")).toEqual({ year: 2026, month0: 10 });
  for (const bad of ["2026-13", "2026-1", "26-11", "2026-11-01", ""]) expect(MonthText.parse(bad)).toBeNull();
});
it("formats and labels", () => {
  expect(MonthText.format({ year: 2027, month0: 0 })).toBe("2027-01");
  expect(MonthText.label("2026-11")).toBe("Nov 2026");
  expect(MonthText.of(new Date(2026, 11, 13))).toBe("2026-12");
});

// MonthPicker.test.ts
it("steps years and picks a month", async () => {
  const onpick = vi.fn();
  const { getByRole } = render(MonthPicker, { value: "2026-11", onpick, ariaLabel: "Month" });
  await user.click(getByRole("button", { name: "Month" }));
  expect(getByRole("button", { name: "Nov" })).toHaveAttribute("aria-pressed", "true");
  await user.click(getByRole("button", { name: "Next year" }));
  await user.click(getByRole("button", { name: "Feb" }));
  expect(onpick).toHaveBeenCalledWith("2027-02");
});

// TextField.test.ts
it("commits on change and shows the error", async () => {
  const onchange = vi.fn();
  const { getByLabelText, getByRole } = render(TextField, { id: "amt", label: "Amount", value: "1", error: "Use at most 4 decimal places", onchange });
  const input = getByLabelText("Amount");
  expect(input).toHaveAttribute("aria-invalid", "true");
  expect(getByRole("alert")).toHaveTextContent("Use at most 4 decimal places");
  await user.clear(input); await user.type(input, "2600"); await user.tab();
  expect(onchange).toHaveBeenCalledTimes(1); expect(onchange).toHaveBeenCalledWith("2600");
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** them. Then run the three files again. Expected: PASS.
- [ ] **Step 4: Commit.** `git commit -m "feat(ui): TextField, MonthPicker, colored progress bar"`

---

### Task 8: Projects and tags stores

**Files:**
- Create: `ui/src/stores/{ProjectsStore,TagsStore}.ts`, `ui/src/services/ProjectDraft.ts`, `ui/src/types/projects.ts`, `ui/src/stores/__tests__/support/{FakeProjectsApi,FakeTagsApi}.ts`
- Modify: `ui/src/constants/messages.ts`
- Test: `ui/src/stores/__tests__/{ProjectsStore,TagsStore}.test.ts`, `ui/src/services/__tests__/ProjectDraft.test.ts`

**Interfaces:**
- Consumes: Task 6 `ProjectsApi`, `TagsApi`, `ErrorReporter.attempt`; plan 2 `CatalogStore.createTag`, `ToastStore`.
- Produces:
  - **Types** (`types/projects.ts`):
    - `ProjectDraftState = { id: number | null; name: string; color: string; billable_default: boolean; estimate: string }`;
    - `ProjectsTab = "projects" | "tags"`.
  - **`ProjectDraft`:**
    - `static blank(nextColor: string): ProjectDraftState` (name `""`, billable `true`, estimate `"0"`);
    - `static fromRow(row: ProjectRowView): ProjectDraftState` (estimate `String(row.estimate_hours ?? 0)`);
    - `static input(state: ProjectDraftState): ProjectInput`.
  - **`ProjectsStore(api: ProjectsApi, toasts: ToastStore, onchange: () => void)`:**
    - `page: Readable<ProjectsPage>` (starts `{ rows: [], palette: [], next_color: "" }`) and `showArchived: Readable<boolean>` (starts `false`);
    - `load(): Promise<void>`;
    - `setShowArchived(on: boolean): Promise<void>` sets the flag and reloads;
    - `save(id: number | null, input: ProjectInput): Promise<string | null>` adds or edits. It returns `null` on success (toast `Project created` / `Project saved`, reload, `onchange()`). It returns the message for `invalid_input` and `duplicate_name` (inline in the dialog, no toast); other failures toast and return `""`.
    - `toggleArchived(row: ProjectRowView): Promise<void>` toasts `Project archived` / `Project restored`, reloads and calls `onchange()`;
    - `remove(row: ProjectRowView): Promise<void>` toasts `Project deleted`, reloads and calls `onchange()`. A refusal toasts the server message and leaves the row.
  - **`TagsStore(api: TagsApi, catalog: CatalogStore, toasts: ToastStore, onchange: () => void)`:**
    - `rows: Readable<TagRowView[]>`;
    - `load()`;
    - `add(name: string): Promise<boolean>` goes through `catalog.createTag`. It returns `false` on failure. When the returned id was already in `rows` it toasts `Tag “{name}” already exists`, otherwise `Tag added`. It reloads either way.
    - `remove(row: TagRowView): Promise<void>` toasts `Tag deleted`, reloads, then calls `catalog.load()` and `onchange()`.
  - **`MESSAGES`** gains `projectAdded`, `projectSaved`, `projectArchived`, `projectRestored`, `projectDeleted`, `tagAdded`, `tagDeleted`, `tagExists(name)` and `somethingWrong` (Task 6), with the Global Constraints copy.

- [ ] **Step 1: Write the failing tests.**

```ts
// ProjectsStore.test.ts — api = new FakeProjectsApi(); onchange = vi.fn()
it("load fetches active projects; the switch refetches with archived", async () => {
  await store.load(); expect(api.getPage).toHaveBeenLastCalledWith(false);
  await store.setShowArchived(true); expect(api.getPage).toHaveBeenLastCalledWith(true);
});
it("save adds, toasts, reloads and notifies", async () => {
  expect(await store.save(null, input)).toBeNull();
  expect(api.add).toHaveBeenCalledWith(input);
  expect(get(toasts.current)?.text).toBe("Project created");
  expect(onchange).toHaveBeenCalledTimes(1);
  expect(await store.save(4, input)).toBeNull(); expect(get(toasts.current)?.text).toBe("Project saved");
});
it("save returns a duplicate-name message for the dialog without a toast", async () => {
  api.add.mockRejectedValueOnce({ code: "duplicate_name", message: "The name “Ops” is already taken" });
  expect(await store.save(null, input)).toBe("The name “Ops” is already taken");
  expect(get(toasts.current)).toBeNull(); expect(onchange).not.toHaveBeenCalled();
});
it("a refused delete toasts the store's reason and keeps the row", async () => {
  api.remove.mockRejectedValueOnce({ code: "project_has_entries", message: "It has time entries. Archive it instead." });
  await store.remove(row);
  expect(get(toasts.current)?.text).toBe("It has time entries. Archive it instead.");
  expect(onchange).not.toHaveBeenCalled();
});
it("archive and restore toast and notify", async () => {
  await store.toggleArchived({ ...row, archived: false }); expect(api.setArchived).toHaveBeenCalledWith(row.id, true);
  expect(get(toasts.current)?.text).toBe("Project archived");
  await store.toggleArchived({ ...row, archived: true }); expect(get(toasts.current)?.text).toBe("Project restored");
  expect(onchange).toHaveBeenCalledTimes(2);
});

// TagsStore.test.ts
it("add creates through the catalog and reports an existing tag", async () => { /* rows [{id:7,name:"team"}]; catalog api createTag -> {id:7} -> toast "Tag “team” already exists"; id 8 -> "Tag added" */ });
it("remove deletes, reloads the catalog and notifies the tracker", async () => { /* api.remove(7); catalogApi.listTags called again; onchange once; toast "Tag deleted" */ });

// ProjectDraft.test.ts
it("blank, fromRow and input", () => {
  expect(ProjectDraft.blank("#2BB3A3")).toEqual({ id: null, name: "", color: "#2BB3A3", billable_default: true, estimate: "0" });
  expect(ProjectDraft.fromRow({ ...row, estimate_hours: null }).estimate).toBe("0");
  expect(ProjectDraft.input({ id: 3, name: "Ops", color: "#2BB3A3", billable_default: false, estimate: "40" }))
    .toEqual({ name: "Ops", color: "#2BB3A3", billable_default: false, estimate_hours: "40" });
});
```

  `FakeProjectsApi.row(patch?)` returns Platform API, `#4C8DFF`, estimate 400, `month_label "1:00"`, `estimate_percent 37`, `estimate_label "151 of 400 h, all time"`. `FakeProjectsApi.page(rows?)` adds the 8-color palette and `next_color "#F28C38"`.
- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** them. Then run the three files again. Expected: PASS.
- [ ] **Step 4: Commit.** `git commit -m "feat(ui): projects and tags stores"`

---

### Task 9: Projects screen, project dialog and Tags tab

Also folds in the plan-2 minor where `EntryRow`'s `.row` collides with the global `.row`: rename its root class to `.entry`.

**Files:**
- Create: `ui/src/screens/projects/{ProjectsScreen,ProjectsTable,ProjectDialog,ColorSwatches,TagsPanel}.svelte`, `ui/src/constants/projects.ts`
- Modify: `ui/src/layout/AppShell.svelte`, `ui/src/layout/__tests__/{AppShellHarness.svelte,AppShell.test.ts}`, `ui/src/App.svelte`, `ui/src/screens/tracker/EntryRow.svelte`
- Test: `ui/src/screens/projects/__tests__/{ProjectsScreen,ProjectDialog,TagsPanel}.test.ts`

**Interfaces:**
- Consumes: Task 8 stores and `ProjectDraft`; Task 7 `TextField`, `ProgressBar`; plan 2 `Segmented`, `Switch`, `Checkbox`, `Button`, `IconButton`, `Card`, `Dialog`.
- Produces:
  - **`ProjectsScreen`** props `{ projects: ProjectsStore; tags: TagsStore }`.
    - On mount it calls `projects.load()` and `tags.load()`.
    - It keeps the tab (`ProjectsTab`) and the dialog draft (`ProjectDraftState | null`) as local state.
    - The header has `Projects`, the tab `Segmented` (`ariaLabel "Projects or tags"`) and, on the Projects tab only, the `Show archived` Switch and `+ New project` (primary).
  - **`ProjectsTable`** props `{ rows: ProjectRowView[]; onedit; onarchive; ondelete }`.
    - A `.card` with `overflow-x: auto` and a `table` of `min-width: 760px`, columns and widths per Global Constraints.
    - The name cell is a `th scope="row"` with a color dot; archived rows have muted text plus the `archived` tag.
    - The estimate cell shows `ProgressBar value={percent/100} color={row.color}` above the label, or `No estimate`.
    - The empty copy shows when `rows` is empty.
  - **`ProjectDialog`** props `{ draft: ProjectDraftState; palette: string[]; onsave: (draft) => Promise<string | null>; onclose }`.
    - It uses `Dialog` (`maxWidth "500px"`), `TextField` for Name (`placeholder "Project name"`) and Estimate (`inputmode "numeric"`, width `160px`), `ColorSwatches` and `Checkbox`.
    - It shows the returned message in a `role="alert"` line above the buttons and closes only on `null`.
  - **`ColorSwatches`** props `{ colors: string[]; value: string; onpick }`. Each swatch is a 32px round button, `aria-label "Color {c}"`, `aria-pressed`; the selected one gets the mockup ring `0 0 0 3px var(--panel), 0 0 0 5px {c}`.
  - **`TagsPanel`** props `{ tags: TagsStore }`.
    - Input (`placeholder "New tag"`, `aria-label "New tag name"`) plus `+ Add tag`; Enter also adds. The input clears only when `add` resolves `true`.
    - A card of chips: name, a `.lbl` count and an `IconButton` `close` with `size "sm"` labelled `Delete tag {name}`.
  - **`AppShell`** gains `projects: Snippet` and `settings: Snippet`. Only `calendar` and `reports` keep the placeholder.
  - **`App.svelte`** builds `ProjectsStore` and `TagsStore` with `onchange = () => { void catalog.load(); void trackerStore.load(); }`, and renders `ProjectsScreen` in the `projects` snippet. The `settings` snippet stays `PlaceholderScreen` until Task 11.

- [ ] **Step 1: Write the failing tests.**

```ts
// ProjectsScreen.test.ts — stores over FakeProjectsApi / FakeTagsApi
it("lists projects with month hours and estimate progress", async () => {
  const { findByRole, getByText, getByRole } = renderScreen([row, { ...row, id: 2, name: "Research", estimate_hours: null, estimate_percent: null, estimate_label: null, billable_default: false }]);
  await findByRole("rowheader", { name: /Platform API/ });
  expect(getByText("151 of 400 h, all time")).toBeInTheDocument();
  expect(getByRole("progressbar")).toHaveAttribute("aria-valuenow", "37");
  expect(getByText("No estimate")).toBeInTheDocument();
  expect(getByRole("columnheader", { name: "This month" })).toBeInTheDocument();
});
it("show archived refetches and labels archived rows", async () => {
  await user.click(getByRole("switch", { name: "Show archived" }));
  expect(api.getPage).toHaveBeenLastCalledWith(true);
  expect(await findByText("archived")).toBeInTheDocument();
  expect(getByRole("button", { name: "Restore" })).toBeInTheDocument();
});
it("new project opens with the next color and saves", async () => {
  await user.click(getByRole("button", { name: "+ New project" }));
  expect(getByRole("button", { name: "Color #F28C38" })).toHaveAttribute("aria-pressed", "true");
  await user.type(getByLabelText("Name"), "Ops");
  await user.click(getByRole("button", { name: "Save project" }));
  expect(api.add).toHaveBeenCalledWith({ name: "Ops", color: "#F28C38", billable_default: true, estimate_hours: "0" });
  expect(queryByRole("dialog")).toBeNull();
});
it("delete refused keeps the row and toasts the reason", async () => { /* api.remove rejects project_has_entries; click "Delete project"; row still there */ });

// ProjectDialog.test.ts
it("shows the server message inline and stays open", async () => {
  const onsave = vi.fn().mockResolvedValue("The name “Ops” is already taken");
  // render with draft ProjectDraft.fromRow(row); click "Save project"
  expect(getByRole("alert")).toHaveTextContent("The name “Ops” is already taken");
  expect(getByRole("dialog", { name: "Edit project" })).toBeInTheDocument();
});

// TagsPanel.test.ts
it("adds with Enter, shows counts and deletes", async () => {
  await user.type(getByLabelText("New tag name"), "bugfix{Enter}");
  expect(catalogApi.createTag).toHaveBeenCalledWith("bugfix");
  expect(getByText("2")).toBeInTheDocument(); // FakeTagsApi row "backend", entry_count 2
  await user.click(getByRole("button", { name: "Delete tag backend" }));
  expect(tagsApi.remove).toHaveBeenCalledWith(1);
});

// AppShell.test.ts — harness passes text("Projects body") / text("Settings body")
it("routes Projects and Settings to their snippets", async () => { /* click "Projects" -> "Projects body"; "Settings" -> "Settings body"; "Calendar" still placeholder */ });
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** the screen, its parts, the shell and App wiring, and the `EntryRow` class rename. Then run the four files again, plus `ui/src/screens/tracker/__tests__/RecentEntries.test.ts` for the rename. Expected: PASS.
- [ ] **Step 4: Run `pnpm check`.** Expected: no errors or warnings.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): Projects screen, project dialog and Tags tab"`

---

### Task 10: Settings, override and theme stores

**Files:**
- Create: `ui/src/stores/{SettingsStore,MonthOverrideStore}.ts`, `ui/src/types/settings.ts`, `ui/src/stores/__tests__/support/{FakeSettingsApi,FakeMonthOverrideApi}.ts`
- Modify: `ui/src/stores/ThemeStore.ts`
- Test: `ui/src/stores/__tests__/{SettingsStore,MonthOverrideStore,ThemeStore}.test.ts`

**Interfaces:**
- Consumes: Task 6 `SettingsApi`, `MonthOverrideApi`, `ErrorReporter.{run, attempt}`.
- Produces:
  - **`SettingsStore(api: SettingsApi, toasts: ToastStore)`:**
    - `form: Readable<SettingsForm | null>`, `error: Readable<FieldError | null>`, `preview: Readable<SalaryPreview | null>`, `databasePath: Readable<string>`;
    - `load(): Promise<void>` runs the three fetches in parallel;
    - `change(patch: Partial<SettingsForm>): Promise<void>`;
    - `refreshPreview(): Promise<void>`.
    - Internal state: `saved` (last form from the server), `invalid` (fields the server refused, as typed) and `pending` (sent, not yet answered). The displayed `form` is `{ ...saved, ...invalid, ...pending }`.
    - `change` adds `patch` to `pending` at once, then queues one save after the previous one (a promise chain) with `{ ...saved, ...patch }`, built from the latest `saved` when its turn comes. When the save answers:
      - success: `saved = result.form`, drop the patch's keys from `invalid`, clear `error` once `invalid` is empty, refresh the preview;
      - `result.error`: `invalid = { ...invalid, ...patch }`, `error = result.error`;
      - in every case, drop the patch's keys from `pending`.
  - `OverrideError = { yearMonth: string | null; message: string }` (`types/settings.ts`; `null` is the add row).
  - **`MonthOverrideStore(api: MonthOverrideApi, toasts: ToastStore, onchange: () => void)`:**
    - `rows: Readable<MonthOverrideView[]>`, `error: Readable<OverrideError | null>`;
    - `load()`;
    - `add(yearMonth: string, hours: string): Promise<boolean>`, `setHours(yearMonth: string, hours: string): Promise<void>`, `remove(yearMonth: string): Promise<void>`.
    - Each mutation replaces `rows` with the returned list, clears `error` and calls `onchange()` (App passes `settings.refreshPreview`). An `invalid_input` failure sets `error` for that row (`null` for `add`) through `attempt`.
  - **`ThemeStore`** exposes `choice: Readable<ThemeChoice>` and `choose(theme: ThemeChoice): Promise<void>` (saves through the API, logs on failure). `toggle()` calls `choose` with the opposite of the resolved theme.

- [ ] **Step 1: Write the failing tests.**

```ts
// SettingsStore.test.ts — FakeSettingsApi echoes { form: sent, error: null }, refuses amount containing ","
it("two quick changes both persist without flashing back", async () => {
  await store.load();
  const seen: (string | undefined)[] = [];
  store.form.subscribe((f) => seen.push(f?.amount));
  const a = store.change({ deduct_missing: false });
  const b = store.change({ amount: "3000" });
  expect(get(store.form)?.deduct_missing).toBe(false); // optimistic
  await Promise.all([a, b]);
  expect(api.saveSettings).toHaveBeenCalledTimes(2);
  expect(api.saveSettings.mock.calls[1][0]).toMatchObject({ deduct_missing: false, amount: "3000" });
  expect(get(store.form)).toMatchObject({ deduct_missing: false, amount: "3000" });
  expect(seen.slice(seen.indexOf("3000"))).not.toContain("2600"); // never back to the old amount
});
it("a refused amount keeps its text and message, and other fields still save", async () => {
  await store.change({ amount: "2,600" });
  expect(get(store.form)?.amount).toBe("2,600");
  expect(get(store.error)).toEqual({ field: "amount", message: "Enter a number like 2600 or 18.50" });
  await store.change({ your_name: "Sam" });
  expect(api.saveSettings).toHaveBeenLastCalledWith(expect.objectContaining({ amount: "2600", your_name: "Sam" }));
  expect(get(store.error)?.field).toBe("amount");
  await store.change({ amount: "2700" });
  expect(get(store.error)).toBeNull();
});
it("refreshes the preview after a save, not after a refusal", async () => {
  await store.load(); expect(api.salaryPreview).toHaveBeenCalledTimes(1);
  await store.change({ rounding: "15" }); expect(api.salaryPreview).toHaveBeenCalledTimes(2);
  await store.change({ amount: "x,y" }); expect(api.salaryPreview).toHaveBeenCalledTimes(2);
});

// MonthOverrideStore.test.ts
it("add replaces the rows and notifies; a refusal stays inline", async () => {
  expect(await store.add("2026-11", "120")).toBe(true);
  expect(get(store.rows)).toEqual([{ year_month: "2026-11", hours: 120 }]); expect(onchange).toHaveBeenCalledTimes(1);
  api.set.mockRejectedValueOnce({ code: "invalid_input", message: "Enter whole hours from 0 to 744" });
  expect(await store.add("2026-12", "800")).toBe(false);
  expect(get(store.error)).toEqual({ yearMonth: null, message: "Enter whole hours from 0 to 744" });
  expect(get(toasts.current)).toBeNull();
});
it("setHours errors belong to their row", async () => { /* rejected setHours("2026-11","abc") -> error.yearMonth "2026-11" */ });

// ThemeStore.test.ts (add)
it("choose stores an explicit choice, including system", async () => {
  await store.choose("light"); expect(get(store.choice)).toBe("light");
  await store.choose("system"); expect(api.setTheme).toHaveBeenLastCalledWith("system");
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** them. Then run the three files again. Expected: PASS.
- [ ] **Step 4: Commit.** `git commit -m "feat(ui): settings, month override and theme stores"`

---

### Task 11: Settings screen

**Files:**
- Create: `ui/src/screens/settings/{SettingsScreen,PayCard,MonthOverrides,ReportHeaderCard,PreviewCard,TrackingCard,ThemeCard,DataCard}.svelte`, `ui/src/constants/settings.ts`
- Modify: `ui/src/App.svelte`
- Test: `ui/src/screens/settings/__tests__/{SettingsScreen,MonthOverrides}.test.ts`

**Interfaces:**
- Consumes: Task 10 stores; Task 7 `TextField`, `MonthPicker`, `MonthText`; plan 2 `Segmented`, `Switch`, `TimeField`, `Button`, `IconButton`, `Card`.
- Produces:
  - **`constants/settings.ts`** holds the segmented option lists (`PAY_MODE_OPTIONS`, `CURRENCY_OPTIONS`, `OVERTIME_OPTIONS`, `ROUNDING_OPTIONS`, `THEME_OPTIONS`, typed with the generated enums) and every Settings label from the Global Constraints. Text with a value in it is built by methods on a `SettingsCopy` class: `amountLabel(mode, currency)`, `idleLabel(n)`, `reminderLabel(time)`, `longTimerLabel(n)`, `previewTitle(period)`, `overtimeLine(hours, factor)`, `removeMonth(label)`.
  - **`SettingsScreen`** props `{ settings: SettingsStore; overrides: MonthOverrideStore; theme: ThemeStore }`.
    - On mount it calls `settings.load()` and `overrides.load()`.
    - Layout as in the mockup: a left column (`flex: 3 1 440px`) with `PayCard` and `ReportHeaderCard`, and a right column (`flex: 2 1 300px`) with `PreviewCard`, `TrackingCard`, `ThemeCard` and `DataCard`.
    - Each card gets the field's message from `$error` when `error.field` matches.
  - **`PayCard`:**
    - the five settings with `Segmented` / `TextField` (amount `inputmode "decimal"`, required hours `inputmode "numeric"`) and the deduct `Switch`, shown only when monthly;
    - then `MonthOverrides`, then overtime and rounding in mockup order;
    - every change calls `settings.change({ key: value })`.
  - **`MonthOverrides`** props `{ store: MonthOverrideStore; defaultHours: string }`.
    - A sub-heading, the helper line, and rows of month label (`MonthText.label`), an hours `TextField` (`labelHidden`, label `Required hours for {label}`, width `90px`, error when `error.yearMonth` matches) and a remove `IconButton` `trash`.
    - `Add month` opens an inline add row: a `MonthPicker` (`ariaLabel "Month"`, default `MonthText.of(new Date())`), an hours `TextField` (`labelHidden`, label `Required hours`, default `defaultHours`), `Add` and `Cancel`. The row closes when `add` resolves `true` and shows the `yearMonth: null` error otherwise.
  - **`PreviewCard`** props `{ preview: SalaryPreview | null }`. The mockup's `okSoft` card with the five lines, the `Salary` total in `var(--ok)` and the `Uses last month.` footnote; nothing while `null`.
  - **`TrackingCard`:**
    - four `Switch`es with value-bearing labels;
    - on the right of the first three rows, a compact `TextField` (`labelHidden`, `inputmode "numeric"`, width `64px`) or a `TimeField` for the reminder. Their errors come from `$error`.
    - The behaviour arrives in plan 7; these only store values.
  - **`ThemeCard`:** `Segmented` over `THEME_OPTIONS` bound to `theme.choice` / `theme.choose`.
  - **`DataCard`:** `Database` with the path in `.mono` 12px, two disabled `Button`s and the note.
  - **`App.svelte`** builds `SettingsStore` and `MonthOverrideStore` (`onchange = () => settings.refreshPreview()`) and renders `SettingsScreen` in the `settings` snippet.

- [ ] **Step 1: Write the failing tests.**

```ts
// SettingsScreen.test.ts — fakes: form monthly/USD/"2600"/"145", preview spec example
it("renders pay, preview and data", async () => {
  expect(await findByLabelText("Monthly salary (USD)")).toHaveValue("2600");
  expect(getByText("Preview · Nov 1 – Nov 30, 2026")).toBeInTheDocument();
  expect(getByText("$2,703.10")).toBeInTheDocument();
  expect(getByText("Overtime 5:45 × 1×")).toBeInTheDocument();
  expect(getByRole("button", { name: "Back up (JSON)" })).toBeDisabled();
});
it("segmented and switch changes save the one field", async () => {
  await user.click(getByRole("button", { name: "Hourly rate" }));
  expect(api.saveSettings).toHaveBeenLastCalledWith(expect.objectContaining({ pay_mode: "hourly" }));
  expect(getByLabelText("Hourly rate (USD)")).toBeInTheDocument();
  expect(queryByRole("switch", { name: /Deduct missing hours/ })).toBeNull(); // monthly only
  await user.click(getByRole("button", { name: "IRT (Toman)" }));
  expect(api.saveSettings).toHaveBeenLastCalledWith(expect.objectContaining({ currency: "IRT", amount: "2600" })); // relabel, no conversion
});
it("a refused value shows its message under the field", async () => {
  await user.clear(getByLabelText("Required hours per month")); await user.type(getByLabelText("Required hours per month"), "0"); await user.tab();
  expect(await findByText("Enter whole hours from 1 to 744")).toBeInTheDocument();
  expect(getByLabelText("Required hours per month")).toHaveValue("0");
});
it("tracking labels carry the stored values", async () => {
  expect(await findByRole("switch", { name: "Ask about idle time after 10 min away" })).toBeChecked();
  expect(getByRole("switch", { name: "Remind me to start at 09:30 on workdays" })).toBeInTheDocument();
});
it("theme choice uses the theme store", async () => {
  await user.click(getByRole("button", { name: "Light" })); expect(themeApi.setTheme).toHaveBeenCalledWith("light");
});

// MonthOverrides.test.ts
it("adds a month with the custom picker and removes it", async () => {
  await user.click(getByRole("button", { name: "Add month" }));
  await user.click(getByRole("button", { name: "Month" })); await user.click(getByRole("button", { name: "Nov" }));
  await user.clear(getByLabelText("Required hours")); await user.type(getByLabelText("Required hours"), "120");
  await user.click(getByRole("button", { name: "Add" }));
  expect(api.set).toHaveBeenCalledWith(expect.stringMatching(/^\d{4}-11$/), "120");
  expect(await findByText(/^Nov \d{4}$/)).toBeInTheDocument();
  await user.click(getByRole("button", { name: /^Remove Nov/ })); expect(api.remove).toHaveBeenCalled();
});
it("keeps the add row open with the message on a refusal", async () => { /* api.set rejects invalid_input -> alert text, Add still visible */ });
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** the screen, cards, constants and App wiring. Then run both files again, plus `AppShell.test.ts`. Expected: PASS.
- [ ] **Step 4: Run `pnpm check`.** Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): Settings screen with month overrides and salary preview"`

---

### Task 12: Mock backend for the new commands

Also folds in the plan-2 minor that the `MockBackend` test is thin.

**Files:**
- Create: `ui/src/dev/{MockProjects,MockTags,MockSettings,MockOverrides,MockPay}.ts`
- Modify: `ui/src/dev/{MockBackend,MockDb,MockSeed,MockCatalog}.ts`, `ui/src/types/mock.ts`, `ui/src/constants/mock.ts`
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- Consumes: Task 6 `COMMANDS` and the generated types.
- Produces:
  - **`MockDb`:**
    - `projects: MockProject[]`, where `MockProject = ProjectView & { estimate_minutes: number | null }` (in `types/mock.ts`). `MockCatalog.projects()` maps them back to `ProjectView`.
    - `settings: SettingsForm` (seeded like the mockup: monthly, USD, amount `"2600"`, required `"145"`, `1` overtime, deduct on, rounding off, empty names, tracking on with 10 / `09:30` / 10).
    - `overrides: Map<string, number>`.
  - Seed estimates: `Platform API` 400 h and `Billing migration` 200 h (mockup `seed()`).
  - **`MockProjects`:**
    - `page(includeArchived)`: month and all-time minutes in browser local time, same labels and percent rule as Rust;
    - `add`, `edit`, `setArchived`, `remove`: refuses with `{ code: "project_has_entries", message: "It has time entries. Archive it instead." }` while entries exist.
  - **`MockTags`:** `rows()` and `remove(id)` (strips the tag from entries).
  - **`MockSettings`:**
    - `form()` and `save(form)`, which mirrors the amount and required-hours checks with the Rust messages and accepts everything else;
    - `databasePath()` → `~/.local/share/tallyhour/tallyhour.db`.
  - **`MockOverrides`:** `list`, `set` (month `/^\d{4}-(0[1-9]|1[0-2])$/`, hours `0..744`, the Rust messages) and `remove`, newest first.
  - **`MockPay.preview()`:**
    - last month in local time; required hours = override ?? default;
    - the mockup's `payFor` formula in floating point, formatted like `MoneyFormat` (`$`, `€`, ` IRT`; 2 or 0 decimals).
    - Dev-only and sanctioned by ruling F12: Rust stays the authority.
  - Every new command is registered in `MockBackend`'s handler table.

- [ ] **Step 1: Write the failing test.**

```ts
it("handles every command in COMMANDS", () => {
  const b = backend();
  for (const name of Object.values(COMMANDS)) {
    try { b.handle(name, sampleArgs[name] ?? {}); }
    catch (failure) { expect(String((failure as Error).message ?? "")).not.toContain("unknown command"); }
  }
});
it("projects page, refused delete and estimate label", () => {
  const page = b.handle("get_projects_page", { include_archived: false }) as ProjectsPage;
  expect(page.rows.find((r) => r.name === "Platform API")?.estimate_label).toMatch(/ of 400 h, all time$/);
  expect(() => b.handle("delete_project", { id: platformId })).toThrow(expect.objectContaining({ code: "project_has_entries" }));
});
it("settings refusal, override list and preview", () => {
  const res = b.handle("save_settings", { form: { ...form, required_hours: "0" } }) as SettingsSaveResult;
  expect(res.error?.field).toBe("required_hours");
  b.handle("set_month_override", { year_month: "2026-11", hours: "120" });
  expect(b.handle("list_month_overrides", {})).toEqual([{ year_month: "2026-11", hours: 120 }]);
  expect((b.handle("salary_preview", {}) as SalaryPreview).period_label).toContain("Nov");
});
```

  `sampleArgs` is a `Partial<Record<CommandName, Record<string, unknown>>>` in the test file.
- [ ] **Step 2: Run it.** Expected: FAIL.
- [ ] **Step 3: Implement** the mock parts. Then run the test again. Expected: PASS.
- [ ] **Step 4: Commit.** `git commit -m "feat(ui): mock backend for projects, tags, settings and overrides"`

---

### Task 13: Visual check against the mockup and final checks

**Files:**
- Modify: only what the visual check shows is off (styles, spacing, copy) in Tasks 7, 9 and 11 files.
- Create: screenshots in `.superpowers/sdd/2026-12-13-tallyhour-03-projects-and-settings/`.

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|Export spec for salary report" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900, dark theme.
  3. Compare against the mockup (open `docs/mockup/app.dc.html` in a second page for side-by-side):
     - Projects: tab bar, switch and button alignment, column widths, dot, progress bar color and height (6px), action buttons (34px high, 13px);
     - the project dialog: swatch ring, estimate width;
     - the Tags tab: chips with counts;
     - Settings: two-column wrap, segmented controls, field widths, the `okSoft` preview card, switch rows, Data card;
     - the month overrides list and its add row with the MonthPicker open.
  4. Fix deviations and re-run the affected component tests, one file at a time.
  5. Save these screenshots: `projects-dark.png`, `tags-dark.png`, `project-dialog-dark.png`, `settings-dark.png`, `settings-overrides-dark.png` (add row and picker open). Also save `settings-light.png` after switching the theme to Light in the Theme card.
  6. `list_network_requests`: nothing leaves `localhost`.
  7. Stop the dev server.
- [ ] **Step 3: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 4: Commit** the visual fixes, if there are any: `git add -A && git commit -m "fix(ui): Projects and Settings visual fixes"`. `.superpowers/sdd/` is git-ignored, so the screenshots stay local. Create the folder first if it does not exist.

---

## Self-review

1. **Spec coverage:**
   - Spec 7.1: projects with entries cannot be deleted (Tasks 2, 3, 8, 9); deleting a tag removes it from its entries (Task 3).
   - Spec 7.2 overrides: Tasks 5, 10, 11. Spec 7.6 first bullet: Task 11. Its second bullet (the Reports tile) is deferred to plan 4, as stated in the header.
   - Spec 7.3 working shown in the preview: Task 5. Currency relabel only: Tasks 5 and 11.
   - Spec 7.5:
     - pay, report header and tracking switches with their N values: Tasks 4, 11;
     - theme: Tasks 10, 11;
     - database path: Tasks 4, 11;
     - import and backup: shown disabled, plan 8.
   - Spec 6.6 Projects and Tags tabs and the Project dialog: Task 9.
   - Spec 11, one file at a time: every task.
2. **Step scan:** every code step names a file and a signature; the copy and messages are fixed in Global Constraints. The test stubs that are comments name their exact fixture and assertion.
3. **Type consistency:**
   - `ProjectsPage.next_color` is used in Tasks 2, 8, 9 and 12.
   - `SettingsField`'s snake_case values equal the `SettingsForm` keys (`amount`, `required_hours`, `idle_minutes`, `long_timer_hours`, `reminder_time`).
   - `MonthOverrideApi.set(yearMonth, hours)` sends `{ year_month, hours }`, matching the Task 5 command.
   - The `onchange` callbacks match between Tasks 8, 9, 10 and 11.
4. **Review Focus:** the five items have tests in Tasks 10, 10/4, 4, 2 and 8/9.
5. **Proportion:** the tests carry the values; the bodies are left to the implementer.
