# Tallyhour Plan 10: Work Time Zone — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a Time zone setting. Tallyhour then counts and shows every day, week and month, and every clock time, in the chosen IANA zone instead of the computer's zone.

**Architecture:**
- **Core.** `tallyhour-core` gets `NamedZone`, which implements the existing `LocalZone` trait on top of `chrono-tz`, and `AppZone`, which resolves the setting into either the system zone or a named zone.
  - `Settings` gains `time_zone: Option<String>`. `None` means System.
  - No database migration is needed, because settings are one JSON blob with `#[serde(default)]`.
- **App.** `src-tauri` gets one shared, cloneable `LiveZone`. It is an `Arc<RwLock<AppZone>>` that implements `LocalZone`.
  - It is loaded from the settings at startup and managed as Tauri state.
  - It replaces every `SystemZone` that commands, the tray and the tracking runner pass today.
  - Saving the zone, or restoring a backup, updates it in place, so the change applies with no restart.
  - The zone has its own commands, like the theme. Saving the Settings form never touches it.
- **UI.** A `ZoneClock` class (`Intl.DateTimeFormat` with `timeZone`) answers "what date and time is it in the chosen zone".
  - The shared `AppClock` holder serves the current `ZoneClock`, and `ZoneStore` sets it whenever the zone loads or changes.
  - Every place that reads "now" from a local `Date` switches to `AppClock`.
  - Settings gets a `TimeZoneCard`. The tracker header shows "Times in <zone>" when the zone is not System.
- **Exports** state the zone. The JSON export includes it. The Clockify import dialog names it.

**Tech Stack:**
- Existing: Rust 1.98.1, chrono 0.4.46, Tauri 2.13.1, Svelte 5, Vitest, ts-rs.
- New crate: `chrono-tz`, pinned exact. Use the newest release compatible with chrono 0.4.46, looked up at execution with `cargo search chrono-tz --limit 1`, then `cargo add -p tallyhour-core chrono-tz@=<version>`. Use default features, which include the bundled tz database.
- New direct dependency in `src-tauri`: `iana-time-zone = "=0.1.65"`. It is already in `Cargo.lock` through chrono. It reads the system zone's name.

**Spec:**
- `docs/superpowers/specs/2026-12-14-tallyhour-time-zone-design.md` (binding).
- The main design: `docs/superpowers/specs/2026-12-13-tallyhour-design.md`.

## Global Constraints

- **Never push, tag or publish.** Local commits on `feat/time-zone` only.
- **Setting values:**
  - `time_zone` is `None` (System) or an IANA name.
  - An unknown stored name resolves to System and never errors on load.
  - `set_time_zone` refuses an unknown name with the `AppError` validation variant, whose message is `Unknown time zone: <name>`.
- **Default is System.** Older settings JSON with no `time_zone` loads as `None`.
- **Stored entries are never rewritten.** They stay UTC milliseconds.
- **The `LocalZone` contract is unchanged:**
  - an ambiguous (fall-back) time maps to the earliest instant;
  - a skipped (spring-forward) time gives `None`;
  - `is_ambiguous` is true for a repeated hour.
- **Copy, exact:**
  - Card title: `Time zone`.
  - System option: `System (<system IANA name>)`.
  - Option label: `<name> (UTC±HH:MM)`, for example `Asia/Tehran (UTC+03:30)`, `UTC (UTC+00:00)` and `America/Los_Angeles (UTC-08:00)`. The offset is taken at the current instant.
  - Warning shown under the picker: `Existing entries will be shown in the new zone. Entries near midnight may move to another day, which can change monthly totals.`
  - Tracker header label: `Times in <name>`, shown only when the zone is not System.
  - Export info row label: `Time zone`, with the value `<name> (UTC±HH:MM)` taken at the export's period start.
  - Import dialog line: `Clock times are read in <name>.`
- **Zone list:** the names in `chrono_tz::TZ_VARIANTS` that contain `/` and do not start with `Etc/`, plus `UTC`, sorted by name.
- **Clean code (hard rule):**
  - one responsibility per file;
  - types in `types/`, constants in `constants/`;
  - logic in classes or impl blocks;
  - no free helper functions in test files;
  - no duplicated logic.
- **Memory-limited machine:**
  - one test file per command: `cargo test -p <crate> --test <file> -- --test-threads=1`, `npx vitest run --config ui/vite.config.ts <file> --no-file-parallelism`;
  - never a whole suite;
  - no `pnpm tauri dev` and no app build;
  - check `free -m` before the first cargo command of a task.
- **Generated TS types:** after changing a `ts`-exported Rust type, regenerate with the repo's existing `pnpm types` script, and check it with `pnpm types:check`.
- **Lint before each commit:** `pnpm lint`, plus `pnpm lint:rust` for Rust tasks.

## Review Focus

1. **A session that crosses midnight in the chosen zone but not in the system zone** (Madrid 22:00–23:45 is Tehran 00:30–02:15 the next day). Expected: the entry belongs to the next day in the calendar, the reports and the month total. Tests: Task 1 (`tehran_moves_late_madrid_entry_to_next_day`), Task 2 (`report_uses_live_zone`).
2. **The zone changes while a timer runs or the app is open.** Expected: the tray, the tracker, "today" and the week total follow at once, with no restart. Tests: Task 2 (`live_zone_set_applies_to_clones`), Task 5 (`ZoneStore` sets `AppClock`).
3. **A backup made under one zone, restored into another**, or a backup carrying an unknown name. Expected: the restore brings back the zone, an unknown name becomes System, and nothing is refused. Tests: Task 4.
4. **Daylight-saving edges in a named zone** (`Europe/Berlin` 2026-03-29 02:30 skipped, 2026-10-25 02:30 repeated). Expected: the same behaviour as `SystemZone` today. Tests: Task 1.
5. **Saving the Settings form after choosing a zone.** Expected: the zone survives, because the form has no zone field. Test: Task 3 (`form_save_keeps_time_zone`).

---

## File structure

Rust core (`crates/tallyhour-core/src/`):
- `zone/named_zone.rs`: `NamedZone`.
- `zone/app_zone.rs`: `AppZone`.
- `zone/zone_catalog.rs`: `ZoneCatalog`.
- `zone/offset_label.rs`: `OffsetLabel`.
- Turn `zone.rs` into `zone/mod.rs`, keeping `SystemZone` and `FixedOffsetZone` in `zone/system_zone.rs` and `zone/fixed_offset_zone.rs`. The `tallyhour_core::zone::*` paths stay the same.
- `types/settings.rs`: add the `time_zone` field.
- `types/zone.rs`: `ZoneOption`.
- `constants/zone.rs`: `UTC_NAME` and `EXCLUDED_ZONE_PREFIX`.

App (`src-tauri/src/`):
- `app/live_zone.rs`: `LiveZone`.
- `services/time_zone_service.rs`: `TimeZoneService`.
- `types/zone_view.rs`: `ZoneView`.
- `commands/time_zone.rs`: the three zone commands.
- Changed: `app_builder.rs`, `command_registry.rs`, every command file listed in Task 2, `services/now.rs`, `platform/state_snapshots.rs`, `app/tray_actions.rs`, `commands/backups.rs`, `services/export_job.rs`, and the import preview view.

Export (`crates/tallyhour-export/src/`):
- `types/statement_input.rs`: add `zone_label`.
- `document/info_rows.rs`: add the info row.
- `constants/document.rs`: `ROW_TIME_ZONE`.
- `pdf/page_layout.rs`: show the zone in the header.
- `types/json_export.rs`: add `time_zone`.

UI (`ui/src/`):
- `services/ZoneClock.ts`, `services/AppClock.ts`, `services/ZoneService.ts`.
- `stores/ZoneStore.ts`.
- `screens/settings/TimeZoneCard.svelte`.
- `constants/zone.ts`, `types/zone.ts`.
- Mock: `dev/MockZone.ts`, wired into `MockBackend`.
- Changed: `DayWatch.ts`, `WeekTotal.ts`, `TrackerStore.ts`, `IdleSample.ts`, `DatePicker.svelte`, `MonthPicker.svelte`, `MonthGrid.svelte`, `RangePicker.svelte`, `RangeDraft.ts`, `MonthOverrides.svelte`, `SettingsScreen.svelte`, the tracker header, `ImportDialog.svelte` and `App.svelte`.

---

### Task 1: Named zones in core

**Files:**
- Create the `zone/` module files listed above. Create `types/zone.rs` and `constants/zone.rs`.
- Modify: `crates/tallyhour-core/Cargo.toml` and `types/settings.rs`.
- Tests: `crates/tallyhour-core/tests/named_zone.rs`, `tests/app_zone.rs` and `tests/zone_catalog.rs`. Extend `tests/settings.rs`.

**Interfaces (produces):**
- `NamedZone::parse(name: &str) -> Option<NamedZone>`, `NamedZone::name(&self) -> &str`, and `impl LocalZone for NamedZone`.
- `enum AppZone { System(SystemZone), Named(NamedZone) }`:
  - `AppZone::from_setting(time_zone: Option<&str>) -> AppZone` (an unknown name gives System);
  - `AppZone::name(&self, system_name: &str) -> String`: the IANA name for a named zone, or `system_name` for System. Core does not depend on `iana-time-zone`, so the app layer passes the system name in;
  - `AppZone::is_system(&self) -> bool`;
  - `impl LocalZone for AppZone`, which delegates.
- `OffsetLabel::at(zone: &dyn LocalZone, utc_ms: i64) -> String`. It gives `UTC+03:30`, `UTC-08:00` or `UTC+00:00`, computed as `local(utc_ms) - utc` in minutes.
- `ZoneCatalog::names() -> Vec<&'static str>` (the Global Constraints filter, sorted) and `ZoneCatalog::options(utc_ms: i64) -> Vec<ZoneOption>`.
- `ZoneOption { name: String, label: String }` in `types/zone.rs`, with `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]` like the other core types.
- `Settings.time_zone: Option<String>`, under the struct's existing `#[serde(default)]`.

- [ ] **Step 1:** Add `chrono-tz`, pinned as in the Tech Stack. Split `zone.rs` into the module, without changing behaviour. Run `cargo test -p tallyhour-core --test system_zone -- --test-threads=1` and `--test local_span`: both PASS.
- [ ] **Step 2:** Write the failing tests:
  - `named_zone.rs`:
    - `tehran_moves_late_madrid_entry_to_next_day`: the instant `2026-11-30T22:45:00Z` (Madrid 23:45, Nov 30) is local `2026-12-01 02:15` in `Asia/Tehran`.
    - `tehran_month_starts_at_2030_utc`: `NamedZone::parse("Asia/Tehran").utc_ms(2026-12-01 00:00)` equals `2026-11-30T20:30:00Z`.
    - `berlin_gap_is_none`: 2026-03-29 02:30 gives `None`.
    - `berlin_fallback_takes_earliest`: 2026-10-25 02:30 gives `2026-10-25T00:30:00Z`, and `is_ambiguous` is true.
    - `unknown_name_is_none`: `parse("Mars/Base")` gives `None`.
  - `app_zone.rs`:
    - `none_is_system`;
    - `unknown_falls_back_to_system`;
    - `named_resolves`, where `name("Europe/Madrid")` gives `"Asia/Tehran"`;
    - `system_name_passthrough`, where `name("Europe/Madrid")` for System gives `"Europe/Madrid"`.
  - `zone_catalog.rs`:
    - `contains_tehran_and_berlin_and_utc`;
    - `excludes_etc_and_bare_names_except_utc`, for example no `Etc/GMT+3` and no `EST`;
    - `is_sorted`;
    - `tehran_label` gives `Asia/Tehran (UTC+03:30)` at 2026-12-01;
    - `los_angeles_label_winter` gives `America/Los_Angeles (UTC-08:00)` at 2026-12-01.
  - `settings.rs`:
    - `old_json_without_time_zone_loads_as_none`;
    - `time_zone_round_trips`.
- [ ] **Step 3:** Run each new file alone. Expected: FAIL (they don't compile).
- [ ] **Step 4:** Implement. For an ambiguous time, `NamedZone::utc_ms` picks the smaller instant itself, as `SystemZone::earliest_ms` does.
- [ ] **Step 5:** Run each test file alone (`named_zone`, `app_zone`, `zone_catalog`, `settings`, `system_zone`) with `--test-threads=1`. Expected: PASS. Run `pnpm lint:rust`.
- [ ] **Step 6:** Commit: `feat(core): named time zones and the time_zone setting`.

### Task 2: One live zone for the whole app

**Files:**
- Create: `src-tauri/src/app/live_zone.rs`.
- Modify:
  - `app/app_builder.rs`: build the zone from the settings in `setup`, `manage` it, and pass a clone to `RunnerParts.zone`.
  - `services/now.rs`: `Now::system()` becomes `Now::current(zone: &dyn LocalZone)`.
  - Every caller of `SystemZone` or `Now::system` in `src-tauri/src`: `commands/{idle,timer,exports,calendar,reports,projects,imports,salary,entries,backups}.rs`, `platform/state_snapshots.rs` and `app/tray_actions.rs`.
- Tests: `src-tauri/tests/live_zone.rs`. Extend `report_service.rs` (or `calendar_service.rs`) with one case.

**Interfaces (produces):**
- `#[derive(Clone)] pub struct LiveZone` (an `Arc<RwLock<AppZone>>`):
  - `LiveZone::new(zone: AppZone)`;
  - `LiveZone::set(&self, zone: AppZone)`;
  - `LiveZone::is_system(&self) -> bool`;
  - `LiveZone::name(&self) -> String`, which reads the system name through `iana_time_zone::get_timezone()` and falls back to `"UTC"` if that fails;
  - `impl LocalZone for LiveZone`, which delegates under a read lock and recovers from a poisoned lock, like `with_db`.
- `LiveZone::load(db: &Database) -> LiveZone` reads `SettingsRepo::load`. If the read fails, it uses System.
- Commands take `zone: State<'_, LiveZone>` and pass `&*zone` where they passed `&SystemZone`.

- [ ] **Step 1:** Add `iana-time-zone = "=0.1.65"` to `src-tauri/Cargo.toml`. Do not run `cargo update`; check that `Cargo.lock` changed only in that dependency entry.
- [ ] **Step 2:** Write the failing tests:
  - `live_zone.rs`:
    - `live_zone_set_applies_to_clones`: a clone sees the new zone after `set`.
    - `load_reads_setting`: with `Asia/Tehran` saved, `load` gives a zone whose `local(..)` matches Tehran.
    - `load_unknown_is_system`.
    - `poisoned_lock_still_reads`.
  - In `report_service.rs`, `report_uses_live_zone`: an entry at `2026-11-30T22:45Z`, reported with a Tehran `LiveZone`, lands in December's report, not November's.
- [ ] **Step 3:** Run each new test file alone. Expected: FAIL.
- [ ] **Step 4:** Implement, and replace every `SystemZone` and `Now::system` use in `src-tauri/src`. Afterwards, `grep -rn "SystemZone\|Now::system" src-tauri/src` must show only `live_zone.rs`.
- [ ] **Step 5:** Run, one file at a time: `live_zone`, `report_service`, `calendar_service`, `timer_service`, `entry_service`, `tracking_runner`, `reminders`, `idle_service`, `backup_service`, `import_service`, `export_service`, `salary_preview`, `project_service` and `ipc`. Expected: all PASS. Run `pnpm lint:rust`.
- [ ] **Step 6:** Commit: `feat(app): one live time zone shared by commands, tray and runner`.

### Task 3: Time zone commands

**Files:**
- Create: `services/time_zone_service.rs`, `types/zone_view.rs` and `commands/time_zone.rs`.
- Modify: `commands/mod.rs`, `app/command_registry.rs` and `types/mod.rs`.
- Tests: `src-tauri/tests/time_zone_service.rs`. Extend `settings_service.rs`.

**Interfaces (produces):**
- `ZoneView { choice: Option<String>, name: String, label: String, is_system: bool }`, exported to TS. Here `label` is `<name> (UTC±HH:MM)` at now.
- `TimeZoneService<'a>::new(db: &'a Database, live: &'a LiveZone)` with:
  - `current(now_ms) -> Result<ZoneView, AppError>`;
  - `options(now_ms) -> Vec<ZoneOption>`, where the first item is the System choice, with `name` = the system IANA name and `label` = `System (<system name>)`, followed by `ZoneCatalog::options`;
  - `set(choice: Option<String>, now_ms) -> Result<ZoneView, AppError>`, which validates, saves the settings and calls `live.set`.
- Commands, snake_case like the others:
  - `get_time_zone() -> ZoneView`;
  - `list_time_zones() -> Vec<ZoneOption>`;
  - `set_time_zone(choice: Option<String>) -> ZoneView`.
  - The UI sends `choice: null` for System. The System item in the list is told apart by `ZoneView.is_system`; in the UI, the first option maps to `null`.

- [ ] **Step 1:** Write the failing tests:
  - `time_zone_service.rs`:
    - `default_is_system`;
    - `set_named_saves_and_updates_live` (the live zone and the reloaded settings both say `Asia/Tehran`);
    - `set_unknown_is_refused`, with the message `Unknown time zone: Mars/Base`, the settings unchanged;
    - `set_none_returns_to_system`;
    - `options_first_is_system`;
    - `label_has_offset`.
  - `settings_service.rs`: `form_save_keeps_time_zone`.
- [ ] **Step 2:** Run each alone. Expected: FAIL.
- [ ] **Step 3:** Implement. Register the commands. Regenerate the TS types.
- [ ] **Step 4:** Run `time_zone_service`, `settings_service` and `ipc` alone, then `pnpm types:check` and `pnpm lint:rust`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(app): time zone commands`.

### Task 4: Exports, JSON, backup and restore, and the Clockify import

**Files:**
- Modify:
  - export: `types/statement_input.rs`, `document/info_rows.rs`, `constants/document.rs`, `pdf/page_layout.rs`, `types/json_export.rs` and the JSON writer;
  - app: `services/export_job.rs`, `commands/backups.rs` (`restore_confirm` reloads the live zone after a successful restore) and the import preview view type (`zone_label`).
- Tests: extend `crates/tallyhour-export/tests/` (the info-rows or CSV test file, and the JSON test file) and `src-tauri/tests/{export_service,backup_service,import_service}.rs`.

**Interfaces:**
- `StatementInput.zone_label: String` (`<name> (UTC±HH:MM)`, set by `ExportJob` at the period start).
- `ROW_TIME_ZONE = "Time zone"`, placed after the `Period` row.
- In the PDF header's left column, the zone label goes under the period label.
- `JsonSettings.time_zone: Option<&'a str>`.
- `ImportPreview.zone_label: String`. If the preview type lives elsewhere, use the existing import preview view.

- [ ] **Step 1:** Write the failing tests:
  - `info_rows_include_time_zone_after_period`;
  - `json_export_has_time_zone`;
  - export_service: `csv_states_zone`;
  - backup_service:
    - `restore_brings_back_time_zone` (back up with `Asia/Tehran` set, change to System, restore, and settings plus the live zone say Tehran);
    - `restore_unknown_zone_becomes_system_not_refused`;
  - import_service: `preview_names_zone`.
  - Update the export fixture (`tests/support/fixture.rs`) with a `zone_label`.
- [ ] **Step 2:** Run each alone. Expected: FAIL.
- [ ] **Step 3:** Implement.
  - `BackupCheck` must NOT refuse an unknown zone (ruling R7: never refuse our own backup).
  - The reload happens in `restore_confirm`, after `confirm`: `live.set(AppZone::from_setting(..))`, reading the restored settings.
- [ ] **Step 4:** Run, one file at a time: the touched export test files, `export_service`, `backup_service` and `import_service`. Expected: PASS. Then `pnpm lint:rust` and `pnpm types:check`.
- [ ] **Step 5:** Commit: `feat: exports, backups and import state the time zone`.

### Task 5: UI clock follows the chosen zone

**Files:**
- Create: `ui/src/services/ZoneClock.ts`, `services/AppClock.ts`, `services/ZoneService.ts`, `stores/ZoneStore.ts`, `types/zone.ts` (the `ZoneApi` interface) and `dev/MockZone.ts`.
- Modify:
  - wiring: `dev/MockBackend.ts` (the three commands; the mock's system name is `Europe/Madrid`) and `App.svelte` (create `ZoneStore`, `load()` at start);
  - `stores/DayWatch.ts`, `services/WeekTotal.ts`, `stores/TrackerStore.ts` and `services/IdleSample.ts`;
  - `components/{DatePicker,MonthPicker,MonthGrid,RangePicker}.svelte`, `services/RangeDraft.ts` and `screens/settings/MonthOverrides.svelte`.
- Tests:
  - new: `services/__tests__/ZoneClock.test.ts` and `stores/__tests__/ZoneStore.test.ts`;
  - updated: the existing `WeekTotal`, `DayWatch` and `TrackerStore` tests.

**Interfaces:**
- `class ZoneClock`:
  - `constructor(zone: string)`;
  - `today(ms = Date.now()): Date`: the zone's calendar date, as a local-midnight `Date` (`new Date(y, m - 1, d)`), so that all existing `DateText` arithmetic keeps working;
  - `isoDate(ms: number): string`;
  - `clock(ms: number): string` (`HH:MM`, 24h);
  - `weekday(ms: number): number` (0 = Sunday).
  - All use `Intl.DateTimeFormat("en-CA", { timeZone, hourCycle: "h23", ... }).formatToParts`.
- `class AppClock`, holding one static `ZoneClock`:
  - `static current(): ZoneClock`;
  - `static use(clock: ZoneClock): void`;
  - the initial value is `new ZoneClock(Intl.DateTimeFormat().resolvedOptions().timeZone)`.
- `class ZoneStore(api: ZoneApi, toasts)`:
  - `view: Readable<ZoneView | null>`;
  - `options: Readable<ZoneOption[]>`;
  - `load()`, `loadOptions()` and `choose(choice: string | null)`;
  - every view it receives calls `AppClock.use(new ZoneClock(view.name))`, and `choose` afterwards triggers the existing `views.reload()` and `timerSync.refresh()` callback, passed in the constructor.
- `WeekTotal.live` compares dates, not instants: the running start's `AppClock.current().isoDate(..)` must be greater than or equal to this week's Monday ISO date, which is derived from `today()`. Remove `mondayStartMs`.
- Every `new Date()` meaning "now or today" becomes `AppClock.current().today()`. `TimeText.clock(date)` call sites for live instants become `AppClock.current().clock(ms)`. Pure arithmetic on dates the user picked is unchanged.

- [ ] **Step 1:** Write the failing tests:
  - `ZoneClock.test.ts`, for the instant `2026-11-30T22:45:00Z`:
    - `Asia/Tehran` gives `2026-12-01`, `02:15` and weekday 2;
    - `America/Los_Angeles` gives `2026-11-30` and `14:45`;
    - `today()` returns a `Date` whose `getFullYear/getMonth/getDate` match the zone date.
  - `ZoneStore.test.ts`:
    - `load sets AppClock`;
    - `choose calls api and reloads views`;
    - `choose failure toasts and keeps the old zone`.
  - `WeekTotal`: a timer that started Sunday 23:00 Madrid is Monday in Tehran, so it counts this week under Tehran.
- [ ] **Step 2:** Run each alone. Expected: FAIL.
- [ ] **Step 3:** Implement and migrate the call sites. Afterwards, `grep -rn "new Date()" ui/src --include=*.ts --include=*.svelte | grep -v "__tests__\|/dev/"` must show only `AppClock.ts` and `ZoneClock.ts`.
- [ ] **Step 4:** Run, one file at a time: every test file under `ui/src` that imports a changed file. Find them with `grep -rl` on the changed names. Then `pnpm lint`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ui): clock, today and week follow the chosen time zone`.

### Task 6: Settings card, tracker label, import line

**Files:**
- Create: `ui/src/screens/settings/TimeZoneCard.svelte` and `ui/src/constants/zone.ts` (the copy from Global Constraints).
- Modify: `SettingsScreen.svelte` (the card goes after the theme card and receives `ZoneStore`), the tracker screen header component, `ImportDialog.svelte` and `App.svelte` (pass the store).
- Tests: `screens/settings/__tests__/TimeZoneCard.test.ts`, plus one case each in the existing tracker-header and `ImportDialog` tests.

**Behaviour:**
- The card has a text filter and a list (reuse the existing `PickerFilter` service).
- The current choice is marked.
- The warning copy shows under the list.
- Picking an item calls `ZoneStore.choose` immediately, like the theme card.

- [ ] **Step 1:** Write the failing tests:
  - `TimeZoneCard.test.ts`:
    - `shows System first with the system name`;
    - `filter narrows to Asia/Tehran`;
    - `picking calls choose with the name`;
    - `picking System calls choose with null`;
    - `shows the warning text`.
  - Tracker header: `shows Times in Asia/Tehran when not system` and `hides the label for system`.
  - `ImportDialog`: `names the zone`.
- [ ] **Step 2:** Run each alone. Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run each touched test file alone, then `pnpm lint`. Expected: PASS.
- [ ] **Step 5:** Commit: `feat(ui): time zone settings card and zone labels`.

### Task 7: Docs and final checks

**Files:**
- Modify: `docs/superpowers/specs/2026-12-13-tallyhour-design.md`, `README.md` and `CHANGELOG.md`.

- [ ] **Step 1:** In the main spec, change the line "Days, weeks and months are worked out in the machine's local time zone." to "Days, weeks and months are worked out in the time zone chosen in Settings (default: the machine's)."
- [ ] **Step 2:** Add a short "Work time zone" paragraph to the README's features section. Add `- Time zone setting: count and show hours in your employer's time zone.` under `[0.1.0]` in the CHANGELOG. Run `pnpm exec prettier --write` on both.
- [ ] **Step 3:** Run `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`, `pnpm check:version` and `pnpm check:bundle`. Expected: all clean.
- [ ] **Step 4:** Commit: `docs: time zone setting`.

## Owner manual checks

1. Set the zone to `Asia/Tehran` in `TALLYHOUR_DATA_DIR=$(mktemp -d) pnpm tauri dev`. Then:
   - the tracker clock, "Today" and the week total change at once;
   - the tray shows the same running time;
   - the calendar moves late-evening entries to the next day.
2. Export a PDF and a CSV. Both state `Time zone: Asia/Tehran (UTC+03:30)`.
3. Back up, switch to System, restore the backup, and check that Tehran comes back.

## Self-review

- **Spec coverage:**
  - setting and default: Task 1 and Task 3;
  - picker, offset labels and warning: Task 3 and Task 6;
  - applies immediately: Task 2 and Task 5;
  - typed times: Task 2 (the entries and timer commands use the live zone);
  - Clockify import: Task 2 and Task 4;
  - reminders: Task 2 (the runner);
  - tracker label: Task 6;
  - exports and backups: Task 4;
  - DST: Task 1;
  - bad value: Task 1 and Task 4;
  - main spec line: Task 7.
- **Types are consistent across tasks:** `AppZone`, `LiveZone`, `ZoneView`, `ZoneOption`, `ZoneClock` and `AppClock`.
