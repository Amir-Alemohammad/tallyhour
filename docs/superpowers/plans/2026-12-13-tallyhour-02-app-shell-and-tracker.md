# Tallyhour Plan 2: App Shell, Design System and Time Tracker — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship a runnable Tallyhour desktop app with these parts:
- the Tauri 2 shell, with the SQLite file in the right data folder;
- the Svelte design system (theme tokens and shared controls);
- a working Time tracker screen: timer, manual mode, recent entries and the edit dialog.

**Architecture:**
- `src-tauri` is a new workspace member. Its Tauri commands are thin: each one locks the database, builds a small service struct and returns a `ts-rs`-exported view model. All logic lives in services and view mappers that are tested without a window.
- `ui/` is a Vite + Svelte 5 + TypeScript front end with this layering:
  - `services/` call Tauri through one bridge;
  - `stores/` are classes that expose plain `svelte/store` readables;
  - `components/` hold the shared controls;
  - `screens/` and `layout/` compose them.
- Local-time rules (day grouping, local date and time to UTC, overnight spans) live in Rust (`tallyhour-core`), so a single tested implementation decides them.

**Tech Stack:**
- Rust 1.98.1 and Tauri 2.13.1, with `tauri-plugin-single-instance` and `tauri-plugin-window-state`
- `ts-rs` 12
- Svelte 5.61 with runes and Vite 8
- TypeScript 5.9
- Vitest 5 + `@testing-library/svelte` + happy-dom
- ESLint 9 + `eslint-plugin-svelte`, Prettier + `prettier-plugin-svelte`, `svelte-check`
- pnpm 11.1.1
- Fonts bundled through `@fontsource` (the app is offline)

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 2 (anti-goals), 3, 6.4, 6.5, 6.6, 7.1 and 11 apply to this plan. The visual source of truth is `docs/mockup/app.dc.html`: markup in `<x-dc>`, CSS in `<helmet>`, logic in `class Component`. Dark reference: `docs/images/preview-tracker-dark.png`.

**Plan series:** This is plan 2 of 9 (see plan 1). The following are out of scope and belong to later plans:
- Projects, Tags and Settings screens, and the Project dialog: plan 3.
- Reports: plan 4.
- Calendar: plan 6. The entry dialog built here already supports its "Add time" mode.
- Tray, closing to tray, idle detection and reminders: plan 7. Until then, closing the window quits.

## Global Constraints

- **Plan 1 constraints still apply:**
  - toolchain 1.98.1;
  - exact `=x.y.z` pins;
  - MIT license;
  - no floating point for money or durations in Rust;
  - week starts Monday;
  - an entry belongs to the local date it starts on;
  - entry minutes = `(end_ms − start_ms) / 60000`, rounded half up;
  - `H:MM` duration format;
  - `No project` / `#8A949B`.
- **Memory-limited machine** (hard rule):
  - Run tests one file at a time:
    - Rust: `cargo test -p <crate> --test <file> -- --test-threads=1`.
    - UI: `pnpm test <path-to-one-test-file>` (the script already passes `--no-file-parallelism`).
  - Never run a whole suite locally. CI runs the suites.
  - Keep `.cargo/config.toml` `[build] jobs = 2`.
  - Before the first Tauri/WebKit compile of a session, run `free -m` and stop if less than 3 GB is available.
- **Pins:**
  - npm: confirmed on 2026-12-13 with `pnpm view`; use these exact versions.
  - crates: the latest 2.x on 2026-12-13. Do **not** use Tauri 3 alphas.
  - If a pin fails to resolve against its peers, take the newest version that satisfies them and note the change in the commit message.
- **Offline:** the app makes no network calls.
  - No Google Fonts link. Fonts come from `@fontsource/inter`, `@fontsource/jetbrains-mono` and `@fontsource/space-grotesk`.
  - The CSP allows only `'self'`, `ipc:` and `http://ipc.localhost`.
- **No native form controls** (spec anti-goal):
  - Every select, date, time, checkbox and switch is one of the shared controls below.
  - Checkbox and Switch are `appearance: none` inputs styled as in the mockup (`.cb`, `.sw`).
  - No `<select>`, no `type="date"` and no `type="time"` anywhere in `ui/`.
- **Clean code** (hard rule):
  - One responsibility per file.
  - Rust: types in `types/`, constants in `constants/`, logic in `impl` blocks on small structs (no free helper functions).
  - TypeScript:
    - `types/` holds types, `constants/` constants, `services/` pure logic and Tauri calls, `stores/` stateful classes, and `components/`, `layout/` and `screens/` the `.svelte` files.
    - Helpers are static or instance methods on classes, never loose functions at the top of a component or store file.
  - No duplicated logic.
- **Svelte style:**
  - Svelte 5 runes only (`$props`, `$state`, `$derived`, `$bindable`).
  - Callback props are named `on<event>`; no `createEventDispatcher`.
  - Shared state lives in store classes that expose `svelte/store` `Readable`s (spec 16: plain Svelte stores).
- **IPC contract:**
  - Commands use `#[tauri::command(rename_all = "snake_case")]`, so JS argument keys are snake_case (`include_archived`, `start_utc_ms`).
  - Every IPC type derives `ts_rs::TS` with `#[ts(export)]`. `.cargo/config.toml` sets `TS_RS_EXPORT_DIR` to `ui/src/types/generated`.
  - Generated files are committed and never edited by hand.
  - IDs cross the bridge as `i64` (TypeScript `number`).
- **Copy** (exact, from the mockup):
  - Toasts:
    - `Saved {H:MM} on {project}`
    - `Timer started`
    - `Added {H:MM}`
    - `Check the date and times`
    - `Entry updated`
    - `Entry added`
    - `Entry deleted` (with an `Undo` action)
    - `Running entry discarded`
    - `Project “{name}” created`
  - Placeholders:
    - `What are you working on?`
    - `Find or create project…`
    - `New tag`
    - `What did you work on?`
    - `09:00`
  - Empty list: `No time in the last {n} days. Start the timer or add time by hand.`
  - Show-more button: `Show 14 more days`.
  - Toasts last 2800 ms. Toasts with an action last 5000 ms.
- **Theme:**
  - Dark is the default.
  - While `Settings.theme == system`, the app follows `prefers-color-scheme`.
  - The sidebar toggle stores an explicit `dark`/`light`.
  - The toggle reads `Light theme` while dark, and `Dark theme` while light.

## Review Focus

1. **Time zones and clock changes:**
   - An entry that starts at 21:00 UTC appears under the *next* local day in UTC+3:30. Test in Task 4.
   - A manual entry at a local time skipped by a DST jump (Berlin, 2026-03-29 02:30) is refused with a clear error, not silently shifted. Test in Task 1.
2. **A forgotten timer longer than 24 h:** opening it in the edit dialog and changing only the description must keep its stored start and end. The single-date dialog cannot express such a span, so times are sent only when the user changed date, from or to. Tests in Tasks 5 and 15.
3. **Double activation of Start** (double click, or Enter plus a click) must create one running entry, not a zero-minute entry plus a running one. Test in Task 13.
4. **Deleting by mistake:** `Undo` on the `Entry deleted` toast restores the entry with the same start and end. Tests in Tasks 5 and 13.
5. **Restarting while a timer runs:**
   - The running entry is still there after the database file is reopened through the real command layer.
   - The UI clock is derived from its start time, not from when the app opened.
   - Tests in Tasks 6 and 14.

---

## File structure

```
Cargo.toml                                  + member src-tauri, tauri/ts-rs pins, dev profile debug trims
.cargo/config.toml                          + [env] TS_RS_EXPORT_DIR
.gitignore                                  + node_modules/, ui/dist/, src-tauri/gen/, *.db
.github/workflows/ci.yml                    toolchain from rust-toolchain.toml, WebKit apt deps, ui job
package.json  pnpm-lock.yaml                root pnpm project: scripts + pinned deps
eslint.config.js  .prettierrc  .prettierignore
crates/tallyhour-core/
  Cargo.toml                                + optional ts-rs, feature "ts"
  src/zone.rs                               + LocalZone::utc_ms
  src/types/local_span.rs                   LocalSpan
  src/local_span.rs                         impl LocalSpan (parse, to_utc, of_entry, texts)
  src/period_range.rs                       checked date arithmetic
  src/types/error.rs                        + CoreError::InvalidSpan
  src/types/settings.rs                     ThemeChoice gets cfg_attr TS export
  tests/local_span.rs  tests/system_zone.rs
crates/tallyhour-store/
  src/repos/entries.rs                      batched tag loading, earliest_start
  tests/entries.rs                          + two tests
src-tauri/
  Cargo.toml  build.rs  tauri.conf.json  capabilities/default.json
  icons/app-icon.svg (+ generated icons)
  src/main.rs  src/lib.rs
  src/constants/mod.rs                      paths, palette, recent-days, labels, error codes and messages
  src/paths/mod.rs  src/paths/app_paths.rs  AppPaths
  src/errors/mod.rs  src/errors/app_error.rs AppError
  src/app/mod.rs
  src/app/app_state.rs                      AppState (Mutex<Database>)
  src/app/app_builder.rs                    plugins + setup
  src/app/command_registry.rs               CommandRegistry::attach<R: Runtime>
  src/types/mod.rs  app_error_payload.rs  entry_view.rs  day_group_view.rs  recent_entries.rs
            project_view.rs  tag_view.rs  entry_fields.rs  span_input.rs  week_total.rs  now.rs
  src/views/mod.rs
  src/views/catalog_lookup.rs               CatalogLookup
  src/views/entry_view_mapper.rs            EntryViewMapper
  src/views/recent_builder.rs               RecentEntriesBuilder
  src/services/mod.rs  now.rs  timer_service.rs  entry_service.rs  catalog_service.rs  theme_service.rs
  src/commands/mod.rs  timer.rs  entries.rs  catalog.rs  settings.rs
  tests/support/mod.rs  tests/app_paths.rs  tests/app_error.rs  tests/views.rs  tests/timer_service.rs
  tests/entry_service.rs  tests/catalog_service.rs  tests/ipc.rs
ui/
  index.html  vite.config.ts  svelte.config.js  tsconfig.json  src/vite-env.d.ts  src/test/setup.ts
  src/main.ts  src/App.svelte
  src/styles/tokens.css  base.css  controls.css  layout.css
  src/types/generated/*.ts                  ts-rs output (committed)
  src/types/api.ts  picker.ts  nav.ts  tracker.ts  toast.ts  theme.ts  calendar.ts
  src/constants/commands.ts  errors.ts  messages.ts  nav.ts  icons.ts  time.ts  tracker.ts  toast.ts  theme.ts
  src/services/TauriBridge.ts  TrackerService.ts  CatalogService.ts  ThemeService.ts
  src/services/DurationText.ts  TimeText.ts  DateText.ts  CalendarMonth.ts  PickerFilter.ts
  src/services/ThemeController.ts  EntryForm.ts
  src/stores/ToastStore.ts  ThemeStore.ts  NavStore.ts  Ticker.ts  TrackerStore.ts  CatalogStore.ts
  src/components/Icon.svelte  Button.svelte  IconButton.svelte  Card.svelte  Segmented.svelte
  src/components/Checkbox.svelte  Switch.svelte  Kpi.svelte  ProgressBar.svelte  Popover.svelte
  src/components/Picker.svelte  DatePicker.svelte  TimeField.svelte  Dialog.svelte  Toast.svelte
  src/layout/AppShell.svelte  Sidebar.svelte
  src/screens/PlaceholderScreen.svelte
  src/screens/tracker/TrackerScreen.svelte  TimerBar.svelte  ProjectPopover.svelte  TagPopover.svelte
  src/screens/tracker/ManualFields.svelte  RecentEntries.svelte  EntryRow.svelte  EntryDialog.svelte
  src/dev/MockBackend.ts  src/dev/installMock.ts            dev-only (mode "mock"), never in the bundle
  src/**/__tests__/*.test.ts
```

---

### Task 1: Core and store additions for the tracker

These fold in plan 1's deferred items that this plan touches:
- `utc_bounds` can panic near `NaiveDate::MAX`/`MIN`;
- `list_between` makes one tag query per entry (N+1).

**Files:**
- Modify: `crates/tallyhour-core/src/zone.rs`, `src/types/error.rs`, `src/types/mod.rs`, `src/lib.rs`, `src/period_range.rs`, `src/constants/mod.rs`
- Create: `crates/tallyhour-core/src/types/local_span.rs`, `src/local_span.rs`
- Modify: `crates/tallyhour-store/src/repos/entries.rs`
- Test: `crates/tallyhour-core/tests/local_span.rs`, `crates/tallyhour-core/tests/system_zone.rs`, `crates/tallyhour-store/tests/entries.rs`

**Interfaces:**
- Produces:
  - `LocalZone::utc_ms(&self, local: NaiveDateTime) -> Option<i64>`:
    - an ambiguous (fall-back) time maps to the **earliest** instant;
    - a skipped (spring-forward) time gives `None`.
    - `SystemZone` uses `Local.from_local_datetime(..).earliest()`.
    - `FixedOffsetZone` uses `.single()`.
  - `pub struct LocalSpan { pub date: NaiveDate, pub from: NaiveTime, pub to: NaiveTime }` in `types/local_span.rs`.
  - `impl LocalSpan` in `src/local_span.rs`:
    - `parse(date: &str, from: &str, to: &str) -> Result<LocalSpan, CoreError>`:
      - strict `DATE_FORMAT = "%Y-%m-%d"` and `TIME_FORMAT = "%H:%M"` (new core constants);
      - times must be exactly 5 characters.
    - `to_utc(&self, zone: &dyn LocalZone) -> Result<(i64, i64), CoreError>`:
      - start = `date + from`;
      - if `to > from`, end = `date + to`;
      - if `to < from`, end = `(date + 1 day) + to` (spec 7.1: an earlier end means the next day);
      - if `to == from`: `Err(InvalidSpan("end time equals start time"))`;
      - a skipped local time: `Err(InvalidSpan("that time does not exist on this date"))`.
    - `of_entry(start_utc_ms: i64, end_utc_ms: i64, zone: &dyn LocalZone) -> LocalSpan`: the local date of the start, plus the local `HH:MM` of the start and of the end.
    - `date_text(&self) -> String`, `from_text(&self) -> String` and `to_text(&self) -> String` use the same formats.
  - `CoreError::InvalidSpan(String)`.
  - `PeriodRange::utc_bounds` keeps its signature. It uses `checked_sub_days`/`checked_add_days` and falls back to `NaiveDate::MIN`/`MAX` instead of panicking.
  - `EntryRepo::list_between` loads every listed entry's tags with one `SELECT entry_id, tag_id FROM entry_tags WHERE entry_id IN (SELECT id FROM entries WHERE start_utc >= ?1 AND start_utc < ?2)` and fills them in. The `load_tags`-per-entry loop goes away.
  - `EntryRepo::earliest_start(&self) -> Result<Option<i64>, StoreError>` returns `MIN(start_utc)` over all entries.

- [ ] **Step 1: Write the failing core tests** in `tests/local_span.rs`. The helper `utc(y, m, d, h, mi) -> i64` uses `Utc.with_ymd_and_hms(..).timestamp_millis()`.

```rust
#[test]
fn span_resolves_in_fixed_zone() {
    let zone = FixedOffsetZone::new(210); // UTC+3:30
    let span = LocalSpan::parse("2026-11-03", "09:00", "10:30").unwrap();
    assert_eq!(span.to_utc(&zone).unwrap(), (utc(2026, 11, 3, 5, 30), utc(2026, 11, 3, 7, 0)));
}

#[test]
fn earlier_end_means_next_day() {
    let (start, end) = LocalSpan::parse("2026-11-03", "23:30", "01:15").unwrap().to_utc(&FixedOffsetZone::new(0)).unwrap();
    assert_eq!(end - start, 105 * 60_000);
}

#[test]
fn equal_times_and_bad_text_are_rejected() {
    let zone = FixedOffsetZone::new(0);
    assert!(matches!(LocalSpan::parse("2026-11-03", "09:00", "09:00").unwrap().to_utc(&zone), Err(CoreError::InvalidSpan(_))));
    for (d, f, t) in [("2026-13-01", "09:00", "10:00"), ("2026-11-03", "930", "10:00"), ("2026-11-03", "24:00", "10:00"), ("2026-11-03", "9:30", "10:00")] {
        assert!(matches!(LocalSpan::parse(d, f, t), Err(CoreError::InvalidSpan(_))), "{d} {f} {t}");
    }
}

#[test]
fn of_entry_round_trips_and_formats() {
    let zone = FixedOffsetZone::new(210);
    let span = LocalSpan::of_entry(utc(2026, 12, 10, 21, 0), utc(2026, 12, 10, 22, 30), &zone);
    assert_eq!((span.date_text(), span.from_text(), span.to_text()), ("2026-12-11".into(), "00:30".into(), "02:00".into()));
}

#[test]
fn utc_bounds_do_not_panic_at_date_limits() {
    let (from, to) = PeriodRange::utc_bounds(&Period::new(NaiveDate::MAX, NaiveDate::MAX).unwrap());
    assert!(from < to);
    let (from, to) = PeriodRange::utc_bounds(&Period::new(NaiveDate::MIN, NaiveDate::MIN).unwrap());
    assert!(from < to);
}
```

- [ ] **Step 2: Write the DST test** in its own file, `tests/system_zone.rs`. It sets `TZ` for the whole process, so it gets its own process.

```rust
#[test]
fn system_zone_handles_berlin_dst() {
    std::env::set_var("TZ", "Europe/Berlin");
    let gap = LocalSpan::parse("2026-03-29", "02:30", "03:30").unwrap();
    assert!(matches!(gap.to_utc(&SystemZone), Err(CoreError::InvalidSpan(_))));
    let ambiguous = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap().and_hms_opt(2, 30, 0).unwrap();
    assert_eq!(SystemZone.utc_ms(ambiguous), Some(utc(2026, 10, 25, 0, 30))); // earliest = CEST
}
```

- [ ] **Step 3: Write the failing store tests.** Append them to `crates/tallyhour-store/tests/entries.rs`.

```rust
#[test]
fn list_between_gives_each_entry_its_own_tags() {
    let db = migrated();
    let (a, b) = (TagRepo::new(&db).create("backend").unwrap(), TagRepo::new(&db).create("team").unwrap());
    let repo = EntryRepo::new(&db);
    let mut d1 = finished("One", 0, 60_000); d1.tag_ids = vec![a.id];
    let mut d2 = finished("Two", 120_000, 180_000); d2.tag_ids = vec![a.id, b.id];
    repo.create(&d1).unwrap(); repo.create(&d2).unwrap();
    let listed = repo.list_between(0, 1_000_000).unwrap();
    assert_eq!(listed[0].tag_ids, vec![a.id, b.id]); // newest first
    assert_eq!(listed[1].tag_ids, vec![a.id]);
}

#[test]
fn earliest_start_tracks_the_oldest_entry() {
    let db = migrated(); let repo = EntryRepo::new(&db);
    assert_eq!(repo.earliest_start().unwrap(), None);
    repo.create(&finished("Late", 500_000, 560_000)).unwrap();
    repo.create(&finished("Early", 100_000, 160_000)).unwrap();
    assert_eq!(repo.earliest_start().unwrap(), Some(100_000));
}
```

- [ ] **Step 4: Run each file and see it fail.**
  - `cargo test -p tallyhour-core --test local_span -- --test-threads=1`
  - `cargo test -p tallyhour-core --test system_zone -- --test-threads=1`
  - `cargo test -p tallyhour-store --test entries -- --test-threads=1`

  Expected: compile errors (`LocalSpan`, `utc_ms` and `earliest_start` do not exist yet).
- [ ] **Step 5: Implement.** Add the trait method to both zones, `LocalSpan` with its impl, `InvalidSpan`, the checked `utc_bounds`, the batched tag load and `earliest_start`. Add `DATE_FORMAT` and `TIME_FORMAT` to `constants/mod.rs`.
- [ ] **Step 6: Run the three files again, one at a time.** Expected: PASS. Then run `cargo test -p tallyhour-core --test report_rows -- --test-threads=1`. Expected: PASS (it consumes `utc_bounds`).
- [ ] **Step 7: Lint.**
  - Command: `cargo clippy -p tallyhour-core -p tallyhour-store --all-targets -- -D warnings && cargo fmt --all --check`
  - Expected: clean.
- [ ] **Step 8: Commit.** `git add -A && git commit -m "feat(core): local spans and zone inverse; store batches entry tags"`

---

### Task 2: Front-end scaffold, design tokens and global styles

**Files:**
- Create: `package.json`, `eslint.config.js`, `.prettierrc`, `.prettierignore`
- Create: `ui/index.html`, `ui/vite.config.ts`, `ui/svelte.config.js`, `ui/tsconfig.json`, `ui/src/vite-env.d.ts`, `ui/src/test/setup.ts`, `ui/src/main.ts`, `ui/src/App.svelte`
- Create: `ui/src/styles/tokens.css`, `base.css`, `controls.css`, `layout.css`
- Create: `ui/src/services/DurationText.ts`, `ui/src/constants/time.ts`
- Modify: `.gitignore`, `.github/workflows/ci.yml`
- Test: `ui/src/services/__tests__/DurationText.test.ts`, `ui/src/styles/__tests__/tokens.test.ts`

**Interfaces:**
- Produces the root scripts, which every later task uses:

```json
"scripts": {
  "dev": "tauri dev", "build": "tauri build", "tauri": "tauri",
  "vite": "vite --config ui/vite.config.ts",
  "vite:mock": "vite --config ui/vite.config.ts --mode mock",
  "test": "vitest run --config ui/vite.config.ts --no-file-parallelism",
  "check": "svelte-check --workspace ui --tsconfig ./ui/tsconfig.json --fail-on-warnings",
  "lint": "eslint . && prettier --check . && pnpm check",
  "lint:rust": "cargo clippy --workspace --all-targets -- -D warnings && cargo fmt --all --check",
  "types": "cargo test -p tallyhour --lib export_bindings -- --test-threads=1 && cargo test -p tallyhour-core --features ts --lib export_bindings -- --test-threads=1",
  "types:check": "pnpm types && git add -N ui/src/types/generated && git diff --exit-code -- ui/src/types/generated"
}
```

  - `pnpm test <file>` is the only way tests run locally.
  - `"packageManager": "pnpm@11.1.1"`, `"engines": { "node": ">=23.6.0" }`, `"type": "module"`, `"license": "MIT"`, `"version": "0.1.0"`.
- **Dependencies** (exact):
  - `@tauri-apps/api` 2.13.0
  - `@fontsource/inter` 5.3.2
  - `@fontsource/jetbrains-mono` 5.3.1
  - `@fontsource/space-grotesk` 5.3.1
- **devDependencies** (exact):
  - `@tauri-apps/cli` 2.13.1
  - `svelte` 5.61.0
  - `@sveltejs/vite-plugin-svelte` 7.3.3
  - `vite` 8.4.2
  - `vitest` 5.1.2
  - `happy-dom` 21.0.4
  - `@testing-library/svelte` 5.4.2
  - `@testing-library/jest-dom` 8.0.0
  - `@testing-library/user-event` 14.6.15
  - `svelte-check` 4.8.0
  - `typescript` 5.9.3 (not 7.x: `svelte-check` has not been verified with it)
  - `eslint` 9.39.5
  - `@eslint/js` 9.39.5
  - `typescript-eslint` 8.73.0
  - `eslint-plugin-svelte` 3.24.1
  - `eslint-config-prettier` 9.1.2
  - `globals` 17.14.0
  - `prettier` 3.10.1
  - `prettier-plugin-svelte` 4.2.0
- **`ui/vite.config.ts`:**
  - `root` = the `ui/` folder, from `fileURLToPath(new URL(".", import.meta.url))`;
  - plugins `svelte()` and `svelteTesting()` (from `@testing-library/svelte/vite`);
  - `server: { port: 1430, strictPort: true }` (1430, not Dropify's 1420);
  - `clearScreen: false`;
  - `build.outDir: "dist"` (→ `ui/dist`);
  - `test: { environment: "happy-dom", include: ["src/**/__tests__/*.test.ts"], setupFiles: ["src/test/setup.ts"] }`.
- **Produces `DurationText`**:
  - `DurationText.hm(minutes: number): string`: negatives clamp to `0:00`; minutes are rounded.
  - `DurationText.hms(ms: number): string`: whole seconds, floored, clamped at 0.
- **Produces `tokens.css`**, copied verbatim from the mockup's `.app` / `.app.light`:
  - `:root` holds the dark values: `--bg:#0B0F17; --panel:#111827; --raise:#1A2233; --line:#243047; --text:#E6EAF2; --muted:#8A96AD; --accent:#6E8BFF; --accentInk:#0A1030; --soft:rgba(110,139,255,.14); --ok:#34C38F; --okSoft:rgba(52,195,143,.12); --warn:#F2A541; --danger:#F26D6D; color-scheme: dark`.
  - `:root[data-theme="light"]` holds the light values: `--bg:#F5F7FA; --panel:#FFFFFF; --raise:#EEF1F6; --line:#DDE3EC; --text:#0F172A; --muted:#5B6577; --accent:#3651D4; --accentInk:#FFFFFF; --soft:rgba(54,81,212,.09); --ok:#16794F; --okSoft:rgba(22,121,79,.09); --warn:#9A5A00; --danger:#C2373A; color-scheme: light`.
  - The mockup hard-codes some values. They become theme-independent tokens:
    - `--stop:#E5484D; --stopInk:#FFFFFF;`
    - `--overlay:rgba(4,7,15,.66);`
    - `--shadowPop:0 16px 40px rgba(0,0,0,.35); --shadowDialog:0 30px 80px rgba(0,0,0,.5); --shadowToast:0 10px 30px rgba(0,0,0,.35);`
    - `--fontBody:Inter,system-ui,sans-serif; --fontMono:'JetBrains Mono',ui-monospace,monospace; --fontHead:'Space Grotesk',Inter,sans-serif;`
    - `--sidebarW:248px;`
- **Global styles:**
  - `base.css` ports the body, `.mono`, `.h`, `.lbl`, `.dot`, the text-input base style and the focus-visible outline.
  - `controls.css` ports `.card`, `.btn`, `.btnp`, `.ib`, `.seg`, `.pk`, `.pop`, `.scrim`, `.opt`, `.cb`, `.sw`, `.overlay`, `.kpi` and `.bar`.
  - Both come from the mockup `<style>` with `.app ` prefixes dropped. Components use these classes rather than re-declaring the styles.

- [ ] **Step 1: Scaffold.**
  - Write `package.json` and run `pnpm install`.
  - Write the configs, `index.html` (`<div id="app">`), `main.ts` and the placeholder `App.svelte` (an `<h1 class="h">Tallyhour</h1>`).
    - `main.ts` imports the three fontsource CSS files (Inter 400/500/600/700, JetBrains Mono 400/600, Space Grotesk 500/700), then the four style files, then mounts `App` with `mount()`.
  - Configure `eslint.config.js`:
    - the flat config is `js.configs.recommended` + `tseslint.configs.recommended` + `svelte.configs["flat/recommended"]` + `prettier`;
    - the `.svelte` parser options use `parser: tseslint.parser`;
    - it ignores `target`, `ui/dist`, `ui/src/types/generated`, `src-tauri/gen`, `docs/mockup` and `.superpowers`.
  - `.prettierrc`: `{ "printWidth": 100, "trailingComma": "all", "plugins": ["prettier-plugin-svelte"] }`.
  - `.gitignore` adds `node_modules/`, `ui/dist/`, `src-tauri/gen/` and `*.db`.
- [ ] **Step 2: Write the failing tests.**

```ts
// DurationText.test.ts
it("formats minutes as H:MM", () => {
  expect(DurationText.hm(9045)).toBe("150:45");
  expect(DurationText.hm(0)).toBe("0:00");
  expect(DurationText.hm(125)).toBe("2:05");
  expect(DurationText.hm(-30)).toBe("0:00");
});
it("formats a running clock as H:MM:SS", () => {
  expect(DurationText.hms(5_045_999)).toBe("1:24:05");
  expect(DurationText.hms(-1)).toBe("0:00:00");
});

// tokens.test.ts — guards the copy of the mockup palette
import tokens from "../tokens.css?raw";
it("defines every mockup token for dark and light", () => {
  const [dark, light] = tokens.split(':root[data-theme="light"]');
  for (const name of ["--bg", "--panel", "--raise", "--line", "--text", "--muted", "--accent", "--accentInk", "--soft", "--ok", "--okSoft", "--warn", "--danger"]) {
    expect(dark).toContain(`${name}:`);
    expect(light).toContain(`${name}:`);
  }
  expect(dark).toContain("--accent:#6E8BFF");
  expect(light).toContain("--accent:#3651D4");
});
```

- [ ] **Step 3: Run each file and see it fail.** `pnpm test ui/src/services/__tests__/DurationText.test.ts`, then `pnpm test ui/src/styles/__tests__/tokens.test.ts`. Expected: FAIL.
- [ ] **Step 4: Implement** `DurationText` (`MINUTES_PER_HOUR` and `MS_PER_SECOND` go in `constants/time.ts`) and the four style files.
- [ ] **Step 5: Run both again.** Expected: PASS. Then `pnpm lint`. Expected: clean. Then `pnpm vite build`. Expected: `ui/dist/index.html` exists, and no file in `ui/dist` references `fonts.googleapis`.
- [ ] **Step 6: Update CI** (`.github/workflows/ci.yml`).
  - Drop the `dtolnay/rust-toolchain` steps. `rust-toolchain.toml` is the single pin, and rustup installs it on the first `cargo` call. This fixes plan 1's "toolchain pin drift" minor.
  - Add a `ui` job:
    - `pnpm/action-setup@v4`
    - `actions/setup-node@v4` with `node-version: 23.6.0` and `cache: pnpm`
    - `pnpm install --frozen-lockfile`
    - `pnpm lint`
    - `pnpm vitest run --config ui/vite.config.ts`: the whole UI suite, CI only.
- [ ] **Step 7: Commit.** `git add -A && git commit -m "feat(ui): Svelte scaffold, design tokens and global styles"`

---

### Task 3: Tauri app crate — data folder, errors, plugins and type export

**Files:**
- Modify: `Cargo.toml`, `.cargo/config.toml`, `crates/tallyhour-core/Cargo.toml`, `crates/tallyhour-core/src/types/settings.rs`, `.github/workflows/ci.yml`
- Create:
  - `src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json`, `capabilities/default.json`, `icons/app-icon.svg` (plus the generated icons)
  - `src-tauri/src/main.rs`, `lib.rs`
  - `src-tauri/src/constants/mod.rs`
  - `src-tauri/src/paths/{mod,app_paths}.rs`
  - `src-tauri/src/errors/{mod,app_error}.rs`
  - `src-tauri/src/types/{mod,app_error_payload}.rs`
  - `src-tauri/src/app/{mod,app_state,app_builder}.rs`
- Test: `src-tauri/tests/app_paths.rs`, `src-tauri/tests/app_error.rs`, `src-tauri/tests/support/mod.rs`

**Interfaces:**
- **Workspace changes:**
  - Workspace: `members = ["crates/*", "src-tauri"]`.
  - New pins:
    - `tauri = "=2.13.1"`
    - `tauri-build = "=2.8.1"`
    - `tauri-plugin-single-instance = "=2.5.5"`
    - `tauri-plugin-window-state = "=2.5.1"`
    - `ts-rs = "=12.0.1"`
  - Add Dropify's `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false`. They keep the build cache small.
  - `.cargo/config.toml` gains `[env] TS_RS_EXPORT_DIR = { value = "ui/src/types/generated", relative = true }`.
- **Core `ts` feature:**
  - The core gets `ts-rs = { workspace = true, optional = true }` and `[features] ts = ["dep:ts-rs"]`.
  - `ThemeChoice` gets `#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]`. It exports as `"system" | "dark" | "light"`.
  - Later plans use the same pattern for other core types.
- **`src-tauri` package:**
  - Package `tallyhour`, version `0.1.0`.
  - `[lib] name = "tallyhour_lib"`, `crate-type = ["staticlib", "cdylib", "rlib"]`.
  - Depends on `tallyhour-core` (features `["ts"]`), `tallyhour-store`, `tauri`, both plugins, `serde`, `serde_json`, `thiserror`, `chrono` and `ts-rs`.
  - Dev-dependency: `tauri` with features `["test"]`, used in Task 6.
- **`tauri.conf.json`:**
  - `productName "Tallyhour"`, `version "0.1.0"`, `identifier "app.tallyhour.Tallyhour"`.
  - `build`:
    - `beforeDevCommand "pnpm vite"`
    - `devUrl "http://localhost:1430"`
    - `beforeBuildCommand "pnpm vite build"`
    - `frontendDist "../ui/dist"`
  - One window: `label "main"`, `title "Tallyhour"`, `width 1280`, `height 820`, `minWidth 900`, `minHeight 600`.
  - CSP: `default-src 'self'; style-src 'self' 'unsafe-inline'; font-src 'self' data:; img-src 'self' data:; connect-src 'self' ipc: http://ipc.localhost; base-uri 'self'; object-src 'none'`.
  - `bundle`: `active true`, `targets ["deb", "appimage", "dmg"]`, plus the generated icon list.
  - `capabilities/default.json`: `windows ["main"]`, `permissions ["core:default"]`.
- **Constants** (`src/constants/mod.rs`):
  - `DATA_DIR_NAME = "tallyhour"`
  - `DB_FILE_NAME = "tallyhour.db"`
  - `DATA_DIR_ENV = "TALLYHOUR_DATA_DIR"` (a dev and test override)
  - `MAIN_WINDOW_LABEL = "main"`
  - error codes: `"not_found"`, `"duplicate_name"`, `"project_has_entries"`, `"invalid_input"`, `"database"`, `"io"`, `"internal"`
- **`AppPaths`:**
  - `AppPaths::resolve(system_data_dir: &Path, override_dir: Option<PathBuf>) -> AppPaths`:
    - an override is used only when it is absolute;
    - otherwise the data folder is `system_data_dir/tallyhour`.
  - `data_dir(&self) -> &Path` and `db_path(&self) -> PathBuf` (`<data_dir>/tallyhour.db`).
  - At runtime, `system_data_dir` is `app.path().data_dir()`. That is `~/.local/share` on Linux (honoring `XDG_DATA_HOME`) and `~/Library/Application Support` on macOS, which gives exactly the paths in spec section 3. Do not use `app_data_dir()`: it would use the identifier.
- **`AppError`** (thiserror):
  - Variants: `NotFound`, `DuplicateName(String)`, `ProjectHasEntries`, `InvalidInput(String)`, `Database(String)`, `Io(String)`, `Internal(String)`.
  - `AppError::code(&self) -> &'static str`.
  - `AppError::payload(&self) -> AppErrorPayload`.
  - `impl Serialize for AppError` serializes the payload.
  - `From<StoreError>`:
    - `NotFound → NotFound`, `DuplicateName → DuplicateName`, `ProjectHasEntries → ProjectHasEntries`;
    - `InvalidEntry`/`InvalidOverride → InvalidInput`;
    - `Core(e) → From<CoreError>`;
    - `Sqlite`/`Serde → Database`, `Io → Io`.
  - `From<CoreError>`: `ArithmeticOverflow → Internal`; everything else → `InvalidInput(e.to_string())`.
- **`AppErrorPayload`:** `{ code: String, message: String }`, with TS export.
- **`AppState`:**
  - `pub struct AppState { db: Mutex<Database> }`
  - `AppState::open(paths: &AppPaths) -> Result<AppState, AppError>` opens the file and runs `migrate()`.
  - `AppState::with_db<T>(&self, f: impl FnOnce(&Database) -> Result<T, AppError>) -> Result<T, AppError>`: a poisoned lock maps to `Internal`.
- **`AppBuilder`:**
  - `AppBuilder::build(builder: Builder<Wry>) -> Builder<Wry>`, with plugins in this order:
    1. `single_instance` first: it shows, unminimizes and focuses the `main` window;
    2. `window_state`.
  - The setup hook:
    1. resolves `AppPaths`;
    2. calls `AppState::open`;
    3. calls `app.manage(state)`.
    - On failure, it prints the error to stderr and returns `Err`, so the app exits.
  - No close handler: closing quits until plan 7.
  - `lib.rs` `run()` builds and runs it.

- [ ] **Step 1: Check memory.** `free -m`. Expected: at least 3 GB available. If not, stop and report.
- [ ] **Step 2: Write the failing tests.** `tests/support/mod.rs` provides `tempdir()`: a unique folder under `std::env::temp_dir()` named from the pid and a counter, removed by a `Drop` guard. This also fixes plan 1's "tempdir never cleaned" minor for the new tests.

```rust
// tests/app_paths.rs
#[test]
fn default_data_folder_is_tallyhour_under_system_data_dir() {
    let paths = AppPaths::resolve(Path::new("/home/u/.local/share"), None);
    assert_eq!(paths.db_path(), PathBuf::from("/home/u/.local/share/tallyhour/tallyhour.db"));
}
#[test]
fn absolute_override_wins_and_relative_is_ignored() {
    assert_eq!(AppPaths::resolve(Path::new("/base"), Some("/tmp/th".into())).data_dir(), Path::new("/tmp/th"));
    assert_eq!(AppPaths::resolve(Path::new("/base"), Some("rel".into())).data_dir(), Path::new("/base/tallyhour"));
}
#[test]
fn opening_state_creates_and_migrates_the_file() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    AppState::open(&paths).unwrap();
    assert!(paths.db_path().exists());
    AppState::open(&paths).unwrap(); // second start-up: migrate is a no-op
}

// tests/app_error.rs
#[test]
fn store_errors_map_to_codes() {
    assert_eq!(AppError::from(StoreError::DuplicateName("Research".into())).code(), "duplicate_name");
    assert_eq!(AppError::from(StoreError::NotFound).code(), "not_found");
    assert_eq!(AppError::from(StoreError::Core(CoreError::InvalidSpan("x".into()))).code(), "invalid_input");
}
#[test]
fn serializes_as_code_and_message() {
    let json = serde_json::to_value(AppError::InvalidInput("Give the project a name".into())).unwrap();
    assert_eq!(json["code"], "invalid_input");
    assert!(json["message"].as_str().unwrap().contains("Give the project a name"));
}
```

- [ ] **Step 3: Generate the icons.**
  - Write `src-tauri/icons/app-icon.svg`, the mockup logo at 1024×1024:
    - a rounded square, `rx` ≈ 30% of the side, filled `#6E8BFF`;
    - the three bars and the slash from the mockup's `path`, stroked `#0A1030`, with the stroke width scaled.
  - Run `pnpm tauri icon src-tauri/icons/app-icon.svg`.
- [ ] **Step 4: Implement** the crate and the core feature. Then run `cargo build -p tallyhour`.
  - Expected: it compiles.
  - If `generate_context!` complains that `ui/dist` is missing, run `pnpm vite build` once and retry.
- [ ] **Step 5: Run the tests, one at a time.**
  - `cargo test -p tallyhour --test app_paths -- --test-threads=1`
  - `cargo test -p tallyhour --test app_error -- --test-threads=1`

  Expected: PASS.
- [ ] **Step 6: Export the types.**
  - Run `pnpm types`.
  - Expected: `ui/src/types/generated/AppErrorPayload.ts` and `ThemeChoice.ts` exist, and `ThemeChoice` is `"system" | "dark" | "light"`.
- [ ] **Step 7: Update CI.**
  - The `clippy` and `test` jobs run `sudo apt-get update && sudo apt-get install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev`.
  - Both jobs also install pnpm and Node, run `pnpm install --frozen-lockfile` and `pnpm vite build`, so `ui/dist` exists.
  - The `ui` job runs `pnpm types:check`. It needs the same apt step.
- [ ] **Step 8: Lint.**
  - Command: `pnpm lint:rust`
  - Expected: clean.
- [ ] **Step 9: Commit.** `git add -A && git commit -m "feat(app): Tauri shell, data folder, errors and ts-rs export"`

---

### Task 4: View models — entry views and recent-day groups

**Files:**
- Create: `src-tauri/src/types/{entry_view,day_group_view,recent_entries,project_view,tag_view,entry_fields,span_input,week_total}.rs`
- Create: `src-tauri/src/views/{mod,catalog_lookup,entry_view_mapper,recent_builder}.rs`
- Modify: `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/views.rs`

**Interfaces:**
- Consumes: `LocalSpan` and `LocalZone` (Task 1), `DurationFormat::hm`, `DateLabels::weekday_day`, `NO_PROJECT_LABEL`, `NO_PROJECT_COLOR`.
- Produces the view types. Every one derives `Serialize, Deserialize, Clone, Debug, PartialEq, TS` with `#[ts(export)]`:

```rust
pub struct EntryView { pub id: i64, pub description: String, pub project_id: Option<i64>, pub project_name: String, pub project_color: String,
    pub tag_ids: Vec<i64>, pub tag_names: Vec<String>, pub billable: bool, pub start_utc_ms: i64, pub end_utc_ms: Option<i64>,
    pub date: String, pub from: String, pub to: Option<String>, pub minutes: Option<i64>, pub range_label: String, pub duration_label: String }
pub struct DayGroupView { pub date: String, pub label: String, pub total_minutes: i64, pub total_label: String, pub entries: Vec<EntryView> }
pub struct RecentEntries { pub days: Vec<DayGroupView>, pub day_count: u32, pub has_more: bool }
pub struct ProjectView { pub id: i64, pub name: String, pub color: String, pub billable_default: bool, pub archived: bool }
pub struct TagView { pub id: i64, pub name: String }
pub struct EntryFields { pub description: String, pub project_id: Option<i64>, pub tag_ids: Vec<i64>, pub billable: bool }
pub struct SpanInput { pub date: String, pub from: String, pub to: String }
pub struct WeekTotal { pub minutes: i64 }
```

  - `EntryFields::draft(&self, start_utc_ms: i64, end_utc_ms: Option<i64>) -> EntryDraft` trims the description.
  - `EntryFields::of_entry(entry: &TimeEntry) -> EntryFields`.
  - `ProjectView::from(&Project)` and `TagView::from(&Tag)`.
- **Constants:**
  - `TODAY_PREFIX = "Today · "`
  - `TIME_RANGE_SEPARATOR = " – "`
  - `RECENT_DAYS_STEP: u32 = 14`
  - `MAX_RECENT_DAYS: u32 = 3660`
- **`CatalogLookup`:**
  - `CatalogLookup::new(projects: Vec<Project>, tags: Vec<Tag>) -> CatalogLookup`
  - `CatalogLookup::load(db: &Database) -> Result<CatalogLookup, AppError>` loads every project (archived ones included) and every tag.
  - `project(&self, id: Option<ProjectId>) -> (String, String)` returns name and color; `None` or an unknown id gives `No project`, `#8A949B`.
  - `tag_names(&self, ids: &[TagId]) -> Vec<String>` is sorted case-insensitively.
- **`EntryViewMapper<'a>`:**
  - `EntryViewMapper::new(lookup: &'a CatalogLookup, zone: &'a dyn LocalZone)`
  - `map(&self, entry: &TimeEntry) -> EntryView`:
    - `date`, `from` and `to` come from `LocalSpan::of_entry`. For a running entry, `date` and `from` are taken from the start and `to` is `None`.
    - `range_label` = `"{from} – {to}"`.
    - `duration_label` = `DurationFormat::hm(minutes)`.
    - While running: `minutes: None`, `range_label: ""`, `duration_label: ""`.
- **`RecentEntriesBuilder`:**
  - `RecentEntriesBuilder::build(entries: &[TimeEntry], mapper: &EntryViewMapper, zone: &dyn LocalZone, today: NaiveDate, day_count: u32, has_more: bool) -> RecentEntries`.
  - It keeps only finished entries whose **local start date** falls in `[today − (day_count − 1), today]`.
  - It groups them by that date, newest day first, and orders entries within a day by start, newest first.
  - Labels: `DateLabels::weekday_day(date)`, prefixed with `Today · ` when the date is today.
  - The total is the sum of the day's minutes, and `total_label` is that total as `H:MM`.

- [ ] **Step 1: Write the failing tests** in `tests/views.rs`. `support` gains `entry(id, start_ms, end_ms: Option<i64>, project: Option<i64>, tags: &[i64])`, `utc(y, m, d, h, mi)` and the fixtures `projects()` (Platform API `#4C8DFF`) and `tags()` (`team`, `backend`).

```rust
#[test]
fn maps_labels_in_local_zone() {
    let zone = FixedOffsetZone::new(210); let lookup = CatalogLookup::new(projects(), tags());
    let v = EntryViewMapper::new(&lookup, &zone).map(&entry(1, utc(2026, 12, 11, 5, 30), Some(utc(2026, 12, 11, 7, 30)), Some(1), &[2, 1]));
    assert_eq!((v.date.as_str(), v.from.as_str(), v.to.as_deref()), ("2026-12-11", "09:00", Some("11:00")));
    assert_eq!((v.range_label.as_str(), v.duration_label.as_str(), v.minutes), ("09:00 – 11:00", "2:00", Some(120)));
    assert_eq!((v.project_name.as_str(), v.project_color.as_str()), ("Platform API", "#4C8DFF"));
    assert_eq!(v.tag_names, vec!["backend", "team"]);
}

#[test]
fn entry_without_project_uses_no_project_label_and_running_has_no_end_labels() {
    let zone = FixedOffsetZone::new(0); let lookup = CatalogLookup::new(projects(), tags());
    let v = EntryViewMapper::new(&lookup, &zone).map(&entry(2, utc(2026, 12, 11, 9, 0), None, None, &[]));
    assert_eq!((v.project_name.as_str(), v.project_color.as_str()), ("No project", "#8A949B"));
    assert_eq!((v.to, v.minutes, v.range_label.as_str(), v.duration_label.as_str()), (None, None, "", ""));
}

#[test]
fn groups_by_local_start_date_newest_first() {
    let zone = FixedOffsetZone::new(210); let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    let entries = vec![
        entry(1, utc(2026, 12, 11, 6, 0), Some(utc(2026, 12, 11, 7, 0)), None, &[]),
        entry(2, utc(2026, 12, 10, 21, 0), Some(utc(2026, 12, 10, 22, 0)), None, &[]), // 00:30 local on Dec 11
        entry(3, utc(2026, 12, 9, 20, 0), Some(utc(2026, 12, 9, 21, 15)), None, &[]),  // 23:30 local Dec 9, ends after midnight
        entry(4, utc(2026, 12, 11, 8, 0), None, None, &[]),                            // running: excluded
    ];
    let r = RecentEntriesBuilder::build(&entries, &mapper, &zone, d(2026, 12, 11), 14, false);
    let labels: Vec<_> = r.days.iter().map(|g| g.label.as_str()).collect();
    assert_eq!(labels, vec!["Today · Fri, Dec 11", "Wed, Dec 9"]);
    assert_eq!(r.days[0].entries.iter().map(|e| e.id).collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!((r.days[0].total_minutes, r.days[0].total_label.as_str()), (120, "2:00"));
    assert_eq!(r.days[1].total_label, "1:15");
}

#[test]
fn window_keeps_exactly_day_count_days() {
    let zone = FixedOffsetZone::new(0); let lookup = CatalogLookup::new(projects(), tags());
    let mapper = EntryViewMapper::new(&lookup, &zone);
    let inside = entry(1, utc(2026, 11, 28, 9, 0), Some(utc(2026, 11, 28, 10, 0)), None, &[]); // today − 13
    let outside = entry(2, utc(2026, 11, 27, 9, 0), Some(utc(2026, 11, 27, 10, 0)), None, &[]); // today − 14
    let r = RecentEntriesBuilder::build(&[inside, outside], &mapper, &zone, d(2026, 12, 11), 14, true);
    assert_eq!(r.days.len(), 1);
    assert_eq!((r.day_count, r.has_more), (14, true));
}
```

- [ ] **Step 2: Run them.** `cargo test -p tallyhour --test views -- --test-threads=1`. Expected: compile errors.
- [ ] **Step 3: Implement** the types, constants and the three view structs.
- [ ] **Step 4: Run them again.** Expected: PASS. Then run `pnpm types`. Expected: eight new `.ts` files in `ui/src/types/generated/`.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(app): entry and recent-day view models"`

---

### Task 5: Timer and entry services

**Files:**
- Create: `src-tauri/src/types/now.rs`, `src-tauri/src/services/{mod,now,timer_service,entry_service}.rs`
- Modify: `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/timer_service.rs`, `src-tauri/tests/entry_service.rs`

**Interfaces:**
- Consumes: `EntryRepo` (including `earliest_start`), `CatalogLookup`, `EntryViewMapper`, `RecentEntriesBuilder`, `EntryFields`, `SpanInput`, `LocalSpan`, `PeriodRange::utc_bounds`, `WorkCalendar::monday_of`, `Clock::now_ms`.
- **`Now`:**
  - `pub struct Now { pub utc_ms: i64, pub today: NaiveDate }` in `types/now.rs`.
  - `Now::at(utc_ms: i64, zone: &dyn LocalZone) -> Now`.
  - `Now::system() -> Now` uses the store `Clock` and `SystemZone`.
- **`TimerService<'a>`:** `TimerService::new(db: &'a Database, zone: &'a dyn LocalZone)`.
  - `running(&self) -> Result<Option<EntryView>, AppError>`
  - `start(&self, fields: &EntryFields, now_ms: i64) -> Result<EntryView, AppError>` stops any running entry first (that is the store's behavior).
  - `stop(&self, now_ms: i64) -> Result<Option<EntryView>, AppError>`
  - `discard(&self) -> Result<bool, AppError>`
  - `update_running(&self, fields: &EntryFields) -> Result<Option<EntryView>, AppError>` keeps the running start and leaves the entry open. It returns `Ok(None)` when nothing runs.
  - `continue_entry(&self, id: i64, now_ms: i64) -> Result<EntryView, AppError>` starts a timer with `EntryFields::of_entry(that entry)`. An unknown id gives `NotFound`.
- **`EntryService<'a>`:** `EntryService::new(db, zone)`.
  - `create(&self, fields: &EntryFields, span: &SpanInput) -> Result<EntryView, AppError>` uses `LocalSpan::parse` and then `to_utc`.
  - `update(&self, id: i64, fields: &EntryFields, span: Option<&SpanInput>) -> Result<EntryView, AppError>`:
    - with `None`, it keeps the stored start and end;
    - with `Some` on a running entry: `InvalidInput(RUNNING_ENTRY_SPAN)`, where `RUNNING_ENTRY_SPAN = "Stop the timer before changing its times"`.
  - `delete(&self, id: i64) -> Result<EntryView, AppError>` returns the deleted entry's view, which the UI needs for Undo.
  - `restore(&self, fields: &EntryFields, start_utc_ms: i64, end_utc_ms: i64) -> Result<EntryView, AppError>` creates an entry with exactly those times.
  - `recent(&self, today: NaiveDate, day_count: u32) -> Result<RecentEntries, AppError>`:
    1. Clamp `day_count` to `1..=MAX_RECENT_DAYS`.
    2. Build the period `[today − (n − 1), today]`.
    3. Fetch `list_between(PeriodRange::utc_bounds(period))`.
    4. `has_more` = `earliest_start()` exists and its local date is before the period's start.
    5. Build with `RecentEntriesBuilder`.
  - `week_total(&self, today: NaiveDate) -> Result<WeekTotal, AppError>` sums the minutes of finished entries whose local start date falls in `[monday_of(today), monday + 6]`. The UI adds the running time live.

- [ ] **Step 1: Write the failing tests.** Use `support::migrated()`, `FixedOffsetZone::new(0)` and `fields("Spec")` (no project, no tags, billable).

```rust
// tests/timer_service.rs
#[test]
fn start_while_running_stops_previous_and_continue_copies_fields() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = TimerService::new(&db, &zone);
    let p = ProjectRepo::new(&db).create("Platform API", "#4C8DFF", true, None).unwrap();
    let a = svc.start(&EntryFields { project_id: Some(p.id.0), ..fields("Spec") }, utc(2026, 12, 11, 9, 0)).unwrap();
    svc.start(&fields("Review"), utc(2026, 12, 11, 10, 0)).unwrap();
    let cont = svc.continue_entry(a.id, utc(2026, 12, 11, 11, 0)).unwrap();
    assert_eq!((cont.description.as_str(), cont.project_name.as_str(), cont.to), ("Spec", "Platform API", None));
    let finished = EntryRepo::new(&db).list_between(0, i64::MAX).unwrap();
    assert_eq!(finished.iter().filter(|e| e.end_utc_ms.is_none()).count(), 1);
}
#[test]
fn update_running_keeps_start_and_stays_open() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = TimerService::new(&db, &zone);
    assert_eq!(svc.update_running(&fields("x")).unwrap(), None);
    let started = svc.start(&fields("Spec"), utc(2026, 12, 11, 9, 0)).unwrap();
    let renamed = svc.update_running(&fields("Renamed")).unwrap().unwrap();
    assert_eq!((renamed.start_utc_ms, renamed.end_utc_ms, renamed.description.as_str()), (started.start_utc_ms, None, "Renamed"));
}
#[test]
fn stop_discard_and_unknown_continue() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = TimerService::new(&db, &zone);
    assert_eq!(svc.stop(0).unwrap(), None);
    svc.start(&fields("Spec"), utc(2026, 12, 11, 9, 0)).unwrap();
    assert_eq!(svc.stop(utc(2026, 12, 11, 10, 24)).unwrap().unwrap().duration_label, "1:24");
    svc.start(&fields("Oops"), utc(2026, 12, 11, 11, 0)).unwrap();
    assert!(svc.discard().unwrap()); assert!(!svc.discard().unwrap());
    assert!(matches!(svc.continue_entry(999, 0), Err(AppError::NotFound)));
}

// tests/entry_service.rs
#[test]
fn create_from_local_span_and_overnight() {
    let db = migrated(); let zone = FixedOffsetZone::new(60); let svc = EntryService::new(&db, &zone);
    let v = svc.create(&fields("Spec"), &span("2026-12-11", "09:00", "10:30")).unwrap();
    assert_eq!((v.start_utc_ms, v.minutes, v.from.as_str()), (utc(2026, 12, 11, 8, 0), Some(90), "09:00"));
    let night = svc.create(&fields("Deploy"), &span("2026-12-11", "23:30", "01:15")).unwrap();
    assert_eq!((night.minutes, night.date.as_str()), (Some(105), "2026-12-11"));
}
#[test]
fn bad_spans_are_invalid_input() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = EntryService::new(&db, &zone);
    assert!(matches!(svc.create(&fields("x"), &span("2026-12-11", "9:3x", "10:00")), Err(AppError::InvalidInput(_))));
    assert!(matches!(svc.create(&fields("x"), &span("2026-12-11", "09:00", "09:00")), Err(AppError::InvalidInput(_))));
}
#[test]
fn update_without_span_keeps_a_26_hour_entry_intact() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = EntryService::new(&db, &zone);
    let long = svc.restore(&fields("Forgot to stop"), utc(2026, 12, 9, 9, 0), utc(2026, 12, 10, 11, 0)).unwrap();
    let edited = svc.update(long.id, &fields("Release prep"), None).unwrap();
    assert_eq!((edited.start_utc_ms, edited.end_utc_ms, edited.minutes), (long.start_utc_ms, long.end_utc_ms, Some(1560)));
    assert_eq!(edited.description, "Release prep");
}
#[test]
fn delete_then_restore_keeps_times() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = EntryService::new(&db, &zone);
    let v = svc.create(&fields("Spec"), &span("2026-12-11", "09:00", "10:00")).unwrap();
    let gone = svc.delete(v.id).unwrap();
    let back = svc.restore(&EntryFields::of_view(&gone), gone.start_utc_ms, gone.end_utc_ms.unwrap()).unwrap();
    assert_eq!((back.start_utc_ms, back.end_utc_ms, back.description.as_str()), (v.start_utc_ms, v.end_utc_ms, "Spec"));
}
#[test]
fn week_total_and_recent_window() {
    let db = migrated(); let zone = FixedOffsetZone::new(0); let svc = EntryService::new(&db, &zone);
    svc.create(&fields("Mon"), &span("2026-12-07", "09:00", "11:00")).unwrap();   // 120, this week
    svc.create(&fields("Fri"), &span("2026-12-11", "09:00", "10:30")).unwrap();   // 90, this week
    svc.create(&fields("Sun"), &span("2026-12-06", "10:00", "11:00")).unwrap();   // 60, last week
    svc.create(&fields("Old"), &span("2026-11-21", "10:00", "11:00")).unwrap();   // 20 days back
    TimerService::new(&db, &zone).start(&fields("Run"), utc(2026, 12, 11, 11, 0)).unwrap();
    assert_eq!(svc.week_total(d(2026, 12, 11)).unwrap().minutes, 210);
    let r14 = svc.recent(d(2026, 12, 11), 14).unwrap();
    assert_eq!((r14.days.len(), r14.has_more), (3, true));
    let r28 = svc.recent(d(2026, 12, 11), 28).unwrap();
    assert_eq!((r28.days.len(), r28.has_more), (4, false));
}
```

  `EntryFields::of_view(&EntryView) -> EntryFields` is added next to `of_entry`. The UI does the same mapping, in Task 13.
- [ ] **Step 2: Run them, one file at a time.**
  - `cargo test -p tallyhour --test timer_service -- --test-threads=1`
  - `cargo test -p tallyhour --test entry_service -- --test-threads=1`

  Expected: compile errors.
- [ ] **Step 3: Implement** `Now`, `TimerService` and `EntryService`. Each method builds `CatalogLookup::load` once and maps through `EntryViewMapper`.
- [ ] **Step 4: Run both files again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(app): timer and entry services"`

---

### Task 6: Catalog and theme services, and the Tauri commands

**Files:**
- Create: `src-tauri/src/services/{catalog_service,theme_service}.rs`, `src-tauri/src/commands/{mod,timer,entries,catalog,settings}.rs`, `src-tauri/src/app/command_registry.rs`
- Modify: `src-tauri/src/app/app_builder.rs`, `src-tauri/src/constants/mod.rs`
- Test: `src-tauri/tests/catalog_service.rs`, `src-tauri/tests/ipc.rs`

**Interfaces:**
- **Constants:**
  - `PROJECT_PALETTE: [&str; 8] = ["#4C8DFF", "#F28C38", "#A77BF3", "#2BB3A3", "#E5484D", "#E6B422", "#3DD68C", "#8A949B"]`
  - `EMPTY_PROJECT_NAME = "Give the project a name"`
  - `EMPTY_TAG_NAME = "Give the tag a name"`
- **`CatalogService<'a>::new(db)`:**
  - `projects(&self, include_archived: bool) -> Result<Vec<ProjectView>, AppError>`
  - `tags(&self) -> Result<Vec<TagView>, AppError>`
  - `create_project(&self, name: &str) -> Result<ProjectView, AppError>` is the quick create from the tracker:
    - the name is trimmed; an empty name gives `InvalidInput(EMPTY_PROJECT_NAME)`;
    - the color is `PROJECT_PALETTE[count of all projects, archived included, % 8]`;
    - `billable_default` is true and there is no estimate;
    - a duplicate gives `DuplicateName`.
  - `create_tag(&self, name: &str) -> Result<TagView, AppError>`:
    - the name is trimmed; an empty name gives `InvalidInput(EMPTY_TAG_NAME)`;
    - if a tag with that name exists (case-insensitive), it returns that tag.
- **`ThemeService<'a>::new(db)`:**
  - `theme(&self) -> Result<ThemeChoice, AppError>`
  - `set_theme(&self, theme: ThemeChoice) -> Result<ThemeChoice, AppError>`: load settings, change `theme`, save.
- **Commands:** every command takes `state: State<'_, AppState>` first and returns `Result<_, AppError>`. Names and arguments are exact. They are sync commands.

| File | Command (args) → result |
|---|---|
| `timer.rs` | `get_running()` → `Option<EntryView>`; `start_timer(fields: EntryFields)` → `EntryView`; `stop_timer()` → `Option<EntryView>`; `discard_timer()` → `bool`; `update_running(fields: EntryFields)` → `Option<EntryView>`; `continue_entry(id: i64)` → `EntryView` |
| `entries.rs` | `create_entry(fields, span: SpanInput)` → `EntryView`; `update_entry(id, fields, span: Option<SpanInput>)` → `EntryView`; `delete_entry(id)` → `EntryView`; `restore_entry(fields, start_utc_ms: i64, end_utc_ms: i64)` → `EntryView`; `list_recent(days: u32)` → `RecentEntries`; `week_total()` → `WeekTotal` |
| `catalog.rs` | `list_projects(include_archived: bool)` → `Vec<ProjectView>`; `list_tags()` → `Vec<TagView>`; `create_project(name: String)` → `ProjectView`; `create_tag(name: String)` → `TagView` |
| `settings.rs` | `get_theme()` → `ThemeChoice`; `set_theme(theme: ThemeChoice)` → `ThemeChoice` |

  Every command follows this pattern and has no other logic:

```rust
#[tauri::command(rename_all = "snake_case")]
pub fn start_timer(state: State<'_, AppState>, fields: EntryFields) -> Result<EntryView, AppError> {
    let now = Now::system();
    state.with_db(|db| TimerService::new(db, &SystemZone).start(&fields, now.utc_ms))
}
```

- **`CommandRegistry::attach<R: Runtime>(builder: Builder<R>) -> Builder<R>`** holds the single `generate_handler![…]` list. `AppBuilder::build` calls it, and so does the IPC test with `tauri::test::mock_builder()`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/catalog_service.rs
#[test]
fn quick_create_trims_and_cycles_palette() {
    let db = migrated(); let svc = CatalogService::new(&db);
    assert_eq!((svc.create_project("  Research ").unwrap().name.as_str()), "Research");
    assert_eq!(svc.projects(true).unwrap()[0].color, "#4C8DFF");
    assert_eq!(svc.create_project("Ops").unwrap().color, "#F28C38");
    assert!(svc.create_project("Ops2").unwrap().billable_default);
}
#[test]
fn empty_and_duplicate_project_names_are_refused() {
    let db = migrated(); let svc = CatalogService::new(&db);
    assert!(matches!(svc.create_project("   "), Err(AppError::InvalidInput(m)) if m == "Give the project a name"));
    svc.create_project("Research").unwrap();
    assert!(matches!(svc.create_project("research"), Err(AppError::DuplicateName(_))));
}
#[test]
fn create_tag_returns_existing_case_insensitively() {
    let db = migrated(); let svc = CatalogService::new(&db);
    let a = svc.create_tag("backend").unwrap();
    assert_eq!(svc.create_tag(" Backend ").unwrap().id, a.id);
    assert_eq!(svc.tags().unwrap().len(), 1);
}
#[test]
fn theme_defaults_to_system_and_persists() {
    let db = migrated(); let svc = ThemeService::new(&db);
    assert_eq!(svc.theme().unwrap(), ThemeChoice::System);
    svc.set_theme(ThemeChoice::Light).unwrap();
    assert_eq!(ThemeService::new(&db).theme().unwrap(), ThemeChoice::Light);
}

// tests/ipc.rs — the real command layer through Tauri's mock runtime, on a database file
#[test]
fn timer_survives_reopening_through_commands() {
    let dir = tempdir(); let paths = AppPaths::resolve(dir.path(), None);
    let fields = json!({ "description": "Spec", "project_id": null, "tag_ids": [], "billable": true });
    {
        let ipc = Ipc::open(&paths); // CommandRegistry::attach(mock_builder()).manage(AppState::open(..)) + a mock webview
        let started: EntryView = ipc.call("start_timer", json!({ "fields": fields }));
        assert_eq!(started.to, None);
    } // app dropped: like quitting
    let ipc = Ipc::open(&paths);
    let running: Option<EntryView> = ipc.call("get_running", json!({}));
    assert_eq!(running.unwrap().description, "Spec");
    let recent: RecentEntries = ipc.call("list_recent", json!({ "days": 14 }));
    assert!(recent.days.is_empty()); // a running entry is not a recent entry
    let stopped: Option<EntryView> = ipc.call("stop_timer", json!({}));
    assert!(stopped.unwrap().minutes.is_some());
}
```

  `support::Ipc` is a test struct:
  - `Ipc::open(paths: &AppPaths) -> Ipc` builds `CommandRegistry::attach(tauri::test::mock_builder())`, manages `AppState::open(paths)`, builds with `mock_context(noop_assets())` and creates a webview window.
  - `Ipc::call<T: DeserializeOwned>(&self, cmd: &str, body: serde_json::Value) -> T` goes through `tauri::test::get_ipc_response` and panics on an error response.
- [ ] **Step 2: Run them, one file at a time.**
  - `cargo test -p tallyhour --test catalog_service -- --test-threads=1`
  - `cargo test -p tallyhour --test ipc -- --test-threads=1`

  Expected: compile errors.
- [ ] **Step 3: Implement** the two services, the four command files and `CommandRegistry`, then wire the registry into `AppBuilder`.
- [ ] **Step 4: Run both files again.** Expected: PASS.
- [ ] **Step 5: Check the generated types and lint.**
  - Run `pnpm types`, then `pnpm lint:rust`.
  - Expected: no generated-file changes beyond Task 4's, and clippy and fmt clean.
- [ ] **Step 6: Commit.** `git add -A && git commit -m "feat(app): catalog and theme services, Tauri commands"`

---

### Task 7: UI bridge and Tauri services

**Files:**
- Create: `ui/src/services/{TauriBridge,TrackerService,CatalogService,ThemeService}.ts`, `ui/src/types/api.ts`, `ui/src/constants/{commands,errors}.ts`
- Test: `ui/src/services/__tests__/TauriBridge.test.ts`, `ui/src/services/__tests__/TrackerService.test.ts`, `ui/src/services/__tests__/CatalogService.test.ts`

**Interfaces:**
- Consumes the generated types: `EntryView`, `RecentEntries`, `ProjectView`, `TagView`, `EntryFields`, `SpanInput`, `WeekTotal`, `ThemeChoice` and `AppErrorPayload`.
- **`COMMANDS`** in `constants/commands.ts` is an `as const` object mapping each name from Task 6 to its string.
- **`INTERNAL_ERROR_CODE = "internal"`.**
- **`TauriBridge`:**
  - `TauriBridge.invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>` rejects only with an `AppErrorPayload`.
  - `TauriBridge.toPayload(failure: unknown): AppErrorPayload`: a payload passes through unchanged; anything else becomes `{ code: "internal", message }`.
- **Interfaces** in `types/api.ts`:

```ts
export interface TrackerApi {
  getRunning(): Promise<EntryView | null>; startTimer(fields: EntryFields): Promise<EntryView>;
  stopTimer(): Promise<EntryView | null>; discardTimer(): Promise<boolean>;
  updateRunning(fields: EntryFields): Promise<EntryView | null>; continueEntry(id: number): Promise<EntryView>;
  createEntry(fields: EntryFields, span: SpanInput): Promise<EntryView>;
  updateEntry(id: number, fields: EntryFields, span: SpanInput | null): Promise<EntryView>;
  deleteEntry(id: number): Promise<EntryView>;
  restoreEntry(fields: EntryFields, startUtcMs: number, endUtcMs: number): Promise<EntryView>;
  listRecent(days: number): Promise<RecentEntries>; weekTotal(): Promise<WeekTotal>;
}
export interface CatalogApi { listProjects(includeArchived: boolean): Promise<ProjectView[]>; listTags(): Promise<TagView[]>;
  createProject(name: string): Promise<ProjectView>; createTag(name: string): Promise<TagView>; }
export interface ThemeApi { getTheme(): Promise<ThemeChoice>; setTheme(theme: ThemeChoice): Promise<ThemeChoice>; }
```

  - `TrackerService implements TrackerApi`, `CatalogService implements CatalogApi` and `ThemeService implements ThemeApi`. Each method is one `TauriBridge.invoke` call with snake_case argument keys.

- [ ] **Step 1: Write the failing tests.** Use `mockIPC` and `clearMocks` from `@tauri-apps/api/mocks`, and record `(cmd, args)` in an array.

```ts
it("sends snake_case argument keys", async () => {
  await new TrackerService().updateEntry(7, FIELDS, null);
  await new TrackerService().restoreEntry(FIELDS, 1000, 61000);
  await new CatalogService().listProjects(false);
  expect(calls).toEqual([
    ["update_entry", { id: 7, fields: FIELDS, span: null }],
    ["restore_entry", { fields: FIELDS, start_utc_ms: 1000, end_utc_ms: 61000 }],
    ["list_projects", { include_archived: false }],
  ]);
});
it("passes an AppErrorPayload through and wraps anything else", async () => {
  mockIPC(() => { throw { code: "duplicate_name", message: "name already exists: Ops" }; });
  await expect(new CatalogService().createProject("Ops")).rejects.toEqual({ code: "duplicate_name", message: "name already exists: Ops" });
  expect(TauriBridge.toPayload("boom")).toEqual({ code: "internal", message: "boom" });
});
```

  Add one test per remaining command: `listRecent(28)` sends `{ days: 28 }`, and `createTag("x")` sends `{ name: "x" }`.
- [ ] **Step 2: Run each file.** For example, `pnpm test ui/src/services/__tests__/TrackerService.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run each file again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): Tauri bridge and API services"`

---

### Task 8: Basic controls

**Files:**
- Create: `ui/src/components/{Icon,Button,IconButton,Card,Segmented,Checkbox,Switch,Kpi,ProgressBar}.svelte`, `ui/src/constants/icons.ts`
- Test: `ui/src/components/__tests__/{Button,Segmented,Toggles,Kpi}.test.ts`

**Interfaces:**
- **`ICONS`** in `constants/icons.ts` maps names to SVG inner markup, copied from the mockup's inline SVGs:
  - `clock`: the tracker nav item and timer mode
  - `calendar`, `reports`, `projects`, `settings`
  - `moon`: the theme toggle
  - `tag`, `trash`, `play`: continue
  - `edit`, `chevron`, `list`: manual mode
  - `close`: draws ✕
- **`Icon.svelte`:** props `name: keyof typeof ICONS`, `size = 16`. It renders `aria-hidden` SVG with `stroke="currentColor"`.
- **`Button.svelte`:**
  - Props: `variant: "default" | "primary" | "stop" = "default"`, `type = "button"`, `disabled = false`, `pressed?: boolean`, `ariaLabel?`, `title?`, `onclick?`, `children: Snippet`, `class?`.
  - Classes: `default` → `.btn`, `primary` → `.btnp`, `stop` → `.btnp` with `background: var(--stop); color: var(--stopInk)`.
- **`IconButton.svelte`:** props `label: string` (required: it becomes both `aria-label` and `title`), `icon`, `size: "md" | "sm" = "md"` (40 px or 32 px), `onclick`.
- **`Card.svelte`:** a `.card` wrapper with props `padding?` and `children`.
- **`Segmented.svelte<T>`:**
  - Props: `options: { value: T; label: string; icon?: IconName }[]`, `value: T`, `onchange(value: T)`, `ariaLabel`, `appearance: "icon" | "text" = "text"`.
  - It renders `.seg` with `role="group"` and each button with `aria-pressed`.
  - Icon appearance (the tracker): the selected item is `color: var(--accent)`; the others are `var(--muted)`.
  - Text appearance: the selected item is `background: var(--accent); color: var(--accentInk)`.
- **`Checkbox.svelte`:** props `checked` (bindable), `label`, `onchange(checked)`. It renders `<label>` around an `input.cb` (`appearance: none`).
- **`Switch.svelte`:** like Checkbox, but `input.sw` with `role="switch"` and `aria-checked`.
- **`Kpi.svelte`:**
  - Props: `label`, `value: string`, `unit?: string`, `tone?: "ok" | "warn" | "danger"`, `children?` (it renders `children` under the value).
  - It renders `.lbl` above `.kpi`.
- **`ProgressBar.svelte`:**
  - Props: `value: number` (a 0..1 fraction, clamped), `tone: "accent" | "ok" = "accent"`.
  - It renders `.bar > i` with `width: {pct}%`, `role="progressbar"`, `aria-valuenow={pct}`, `aria-valuemin=0` and `aria-valuemax=100`.

- [ ] **Step 1: Write the failing tests.** Pass children with `createRawSnippet` from `svelte`.

```ts
it("primary Button uses .btnp and only fires when enabled", async () => {
  const onclick = vi.fn();
  const { getByRole, rerender } = render(Button, { variant: "primary", onclick, children: text("Add") });
  expect(getByRole("button", { name: "Add" })).toHaveClass("btnp");
  await user.click(getByRole("button")); expect(onclick).toHaveBeenCalledOnce();
  await rerender({ disabled: true }); await user.click(getByRole("button")); expect(onclick).toHaveBeenCalledOnce();
});
it("IconButton exposes its label as aria-label and title", () => {
  const { getByRole } = render(IconButton, { label: "Delete entry", icon: "trash" });
  expect(getByRole("button", { name: "Delete entry" })).toHaveAttribute("title", "Delete entry");
});
it("Segmented marks the selected option and reports changes", async () => {
  const onchange = vi.fn();
  const { getByRole } = render(Segmented, { ariaLabel: "Entry mode", appearance: "icon", value: "timer", onchange,
    options: [{ value: "timer", label: "Timer mode", icon: "clock" }, { value: "manual", label: "Manual entry mode", icon: "list" }] });
  expect(getByRole("button", { name: "Timer mode" })).toHaveAttribute("aria-pressed", "true");
  await user.click(getByRole("button", { name: "Manual entry mode" })); expect(onchange).toHaveBeenCalledWith("manual");
});
it("Checkbox and Switch toggle", async () => {
  const onchange = vi.fn();
  const { getByRole } = render(Switch, { label: "Show in top bar", checked: false, onchange });
  await user.click(getByRole("switch")); expect(onchange).toHaveBeenCalledWith(true);
  expect(getByRole("switch")).toHaveAttribute("aria-checked", "true");
});
it("ProgressBar clamps and Kpi shows label and value", () => {
  const { getByRole } = render(ProgressBar, { value: 1.4 });
  expect(getByRole("progressbar")).toHaveAttribute("aria-valuenow", "100");
  const kpi = render(Kpi, { label: "Worked", value: "150", unit: "h" });
  expect(kpi.getByText("Worked")).toBeInTheDocument();
});
```

- [ ] **Step 2: Run each file.** For example, `pnpm test ui/src/components/__tests__/Button.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement** the nine components and `icons.ts`.
- [ ] **Step 4: Run each file again.** Expected: PASS. Then run `pnpm check`. Expected: 0 errors and 0 warnings.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): basic controls"`

---

### Task 9: Popover and Picker

**Files:**
- Create: `ui/src/components/{Popover,Picker}.svelte`, `ui/src/services/PickerFilter.ts`, `ui/src/types/picker.ts`
- Test: `ui/src/services/__tests__/PickerFilter.test.ts`, `ui/src/components/__tests__/Picker.test.ts`

**Interfaces:**
- **Types** in `types/picker.ts`:
  - `PickerItem<V> = { value: V; label: string; short?: string; color?: string; meta?: string; muted?: boolean; separator?: boolean }`
  - `PickerRow<V> = PickerItem<V> & { showSeparator: boolean }`
- **`PickerFilter.visible<V>(items: PickerItem<V>[], query: string): PickerRow<V>[]`:**
  - matches a case-insensitive substring of `label` after trimming the query;
  - `showSeparator` = `separator && !query && index > 0`. This is the mockup's `picker()` rule.
- **`Popover.svelte`:**
  - Props: `open`, `onclose`, `ariaLabel`, `role: "dialog" | "listbox" = "dialog"`, `width?: string`, `children`.
  - When open, it renders `.scrim` (a click calls `onclose`) and `.card.pop`.
  - Escape on the popover calls `onclose` and stops propagation, so an enclosing Dialog stays open.
- **`Picker.svelte<V>`:**
  - Props:
    - `items`, `value`, `onpick(value: V)`, `ariaLabel`
    - `prefix?`: for example `Group by`
    - `neutral?: V`: when set and `value !== neutral`, the trigger gets class `active` (accent border, `--soft` background)
    - `searchable = items.length > 6`
    - `fullWidth = false`
  - The trigger is a `.btn` holding: an optional dot, a `.pre` prefix, the label (`short ?? label`) and a chevron, which gets `.up` while open.
  - Options are `.opt` with `role="option"` and `aria-selected`, and contain:
    - `.ck` (✓ when selected);
    - a dot when `color` is set;
    - the label (`--muted` when `muted`);
    - `.meta` (right-aligned mono).
  - With no rows, it shows `No matches`. Picking closes the popover and calls `onpick`.

- [ ] **Step 1: Write the failing tests.**

```ts
const ITEMS = [{ value: "", label: "No project", muted: true }, { value: "1", label: "Platform API", color: "#4C8DFF", separator: true, meta: "40:00" }, { value: "2", label: "Dashboard UI", color: "#F28C38" }];
it("filters by label and hides separators while searching", () => {
  expect(PickerFilter.visible(ITEMS, "").map((r) => r.showSeparator)).toEqual([false, true, false]);
  const rows = PickerFilter.visible(ITEMS, " PLAT ");
  expect(rows.map((r) => r.label)).toEqual(["Platform API"]); expect(rows[0].showSeparator).toBe(false);
});
it("opens, marks the selection, picks and closes", async () => {
  const onpick = vi.fn();
  const { getByRole, queryByRole } = render(Picker, { items: ITEMS, value: "1", onpick, ariaLabel: "Project" });
  await user.click(getByRole("button", { name: /Platform API/ }));
  expect(getByRole("option", { name: /Platform API/ })).toHaveAttribute("aria-selected", "true");
  await user.click(getByRole("option", { name: /Dashboard UI/ }));
  expect(onpick).toHaveBeenCalledWith("2"); expect(queryByRole("listbox")).toBeNull();
});
it("closes on Escape and shows search only above six items", async () => {
  const { getByRole, queryByRole, queryByPlaceholderText } = render(Picker, { items: ITEMS, value: "", onpick: vi.fn(), ariaLabel: "Project" });
  await user.click(getByRole("button")); expect(queryByPlaceholderText("Search…")).toBeNull();
  await user.keyboard("{Escape}"); expect(queryByRole("listbox")).toBeNull();
});
it("highlights a non-neutral value", () => {
  const { getByRole } = render(Picker, { items: ITEMS, value: "1", neutral: "", onpick: vi.fn(), ariaLabel: "Filter" });
  expect(getByRole("button")).toHaveClass("active");
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run each file again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): popover and list picker"`

---

### Task 10: DatePicker and TimeField

**Files:**
- Create: `ui/src/services/{TimeText,DateText,CalendarMonth}.ts`, `ui/src/types/calendar.ts`, `ui/src/components/{DatePicker,TimeField}.svelte`
- Modify: `ui/src/constants/time.ts`
- Test: `ui/src/services/__tests__/{TimeText,DateText,CalendarMonth}.test.ts`, `ui/src/components/__tests__/{DatePicker,TimeField}.test.ts`

**Interfaces:**
- **Constants:**
  - `WEEKDAY_HEADERS = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]`
  - `MONTH_SHORT` (`Jan` … `Dec`)
  - `MONTH_LONG` (`January` … `December`)
  - `WEEKDAY_SHORT = ["Mon", …, "Sun"]`
  - `TIME_PATTERN = /^(\d{1,2})(?:[:.]?(\d{2}))?$/`, the mockup's `normTime`
  - `MINUTES_PER_DAY = 1440`
- **`TimeText`:**
  - `normalize(text: string): string`: a trimmed match with `h < 24` and `m < 60` becomes `HH:MM`; anything else is returned unchanged.
  - `isValid(text: string): boolean`: exactly `HH:MM`, in range.
  - `spanMinutes(from: string, to: string): number | null`:
    - `null` if either value is invalid;
    - `to < from` adds 1440;
    - equal times give 0.
  - It is the preview counterpart of `LocalSpan::to_utc`. Rust stays the authority on save.
- **`DateText`:**
  - `iso(date: Date): string`
  - `parse(iso: string): Date | null`: local midnight.
  - `addDays(date: Date, n: number): Date`
  - `dayLabel(date: Date, today: Date): string`: `Fri, Dec 11`, plus `, 2025` when the year differs from today's.
- **`CalendarMonth`:**
  - `cells(year: number, month0: number): CalendarCell[]`, where `CalendarCell = { day: number | null; iso: string | null; weekend: boolean }`. Leading blanks make Monday the first column.
  - `title(year, month0): string`: `December 2026`.
- **`DatePicker.svelte`:**
  - Props: `value: string` (ISO), `onpick(iso: string)`, `ariaLabel`.
  - The trigger is a `.btn` with the calendar icon, `DateText.dayLabel` (or `Pick a date` when the value is invalid) and a chevron.
  - The `Popover` has `role="dialog"`, `aria-label "Choose a date"` and width 288 px.
  - The header has ‹ and › `IconButton`s (`Previous month` and `Next month`, size sm) around the title.
  - Below it: the weekday headers, then the day cells.
  - Day cells are buttons with `aria-label = dayLabel` and `aria-pressed` set when selected. Colors:
    - selected: accent background with `--accentInk`;
    - today, not selected: an inset 1 px accent ring with accent text;
    - weekend: `--muted`.
  - The footer has `Today` and `Yesterday` buttons.
- **`TimeField.svelte`:**
  - Props: `value: string` (bindable), `ariaLabel?`, `id?`, `width = "84px"`, `onchange?(value)`.
  - It renders `input.mono` with `inputmode="numeric"`, `maxlength="5"`, `placeholder="09:00"` and centered text.
  - On blur it sets `value = TimeText.normalize(value)` and calls `onchange`.

- [ ] **Step 1: Write the failing tests.**

```ts
it("normalizes typed times", () => {
  for (const [input, out] of [["930", "09:30"], ["9:30", "09:30"], ["1745", "17:45"], ["9", "09:00"], ["9.30", "09:30"], [" 0930 ", "09:30"], ["2460", "2460"], ["abc", "abc"]])
    expect(TimeText.normalize(input)).toBe(out);
});
it("previews span minutes like the Rust rule", () => {
  expect(TimeText.spanMinutes("09:00", "10:30")).toBe(90);
  expect(TimeText.spanMinutes("23:30", "01:15")).toBe(105);
  expect(TimeText.spanMinutes("09:00", "09:00")).toBe(0);
  expect(TimeText.spanMinutes("9:3x", "10:00")).toBeNull();
});
it("labels days with the year only when it differs", () => {
  const today = new Date(2026, 11, 13);
  expect(DateText.dayLabel(new Date(2026, 11, 11), today)).toBe("Fri, Dec 11");
  expect(DateText.dayLabel(new Date(2025, 11, 11), today)).toBe("Thu, Dec 11, 2025");
});
it("lays out months Monday-first", () => {
  const dec = CalendarMonth.cells(2026, 11); // Dec 1 2026 is a Tuesday
  expect(dec[0].day).toBeNull(); expect(dec[1].iso).toBe("2026-12-01"); expect(dec.filter((c) => c.day).length).toBe(31);
  expect(CalendarMonth.cells(2027, 1)[0].iso).toBe("2027-02-01"); // Feb 1 2027 is a Monday
  expect(CalendarMonth.title(2026, 11)).toBe("December 2026");
});
it("DatePicker picks a day, Today, Yesterday and pages months", async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true }); vi.setSystemTime(new Date(2026, 11, 13, 12));
  const onpick = vi.fn();
  const { getByRole, getByText } = render(DatePicker, { value: "2026-12-11", onpick, ariaLabel: "Date" });
  await user.click(getByRole("button", { name: "Date" })); expect(getByText("December 2026")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Wed, Dec 9" })); expect(onpick).toHaveBeenLastCalledWith("2026-12-09");
  await user.click(getByRole("button", { name: "Date" })); await user.click(getByRole("button", { name: "Yesterday" }));
  expect(onpick).toHaveBeenLastCalledWith("2026-12-12");
  await user.click(getByRole("button", { name: "Date" })); await user.click(getByRole("button", { name: "Next month" }));
  expect(getByText("January 2027")).toBeInTheDocument();
});
it("TimeField normalizes on blur", async () => {
  const { getByRole } = render(TimeField, { value: "", ariaLabel: "From" });
  await user.type(getByRole("textbox", { name: "From" }), "930"); await user.tab();
  expect(getByRole("textbox", { name: "From" })).toHaveValue("09:30");
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run each file again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): date picker and time field"`

---

### Task 11: Dialog and Toast

**Files:**
- Create: `ui/src/components/{Dialog,Toast}.svelte`, `ui/src/stores/ToastStore.ts`, `ui/src/types/toast.ts`, `ui/src/constants/toast.ts`
- Test: `ui/src/stores/__tests__/ToastStore.test.ts`, `ui/src/components/__tests__/{Dialog,Toast}.test.ts`

**Interfaces:**
- **Constants and types:**
  - `TOAST_MS = 2800` and `TOAST_ACTION_MS = 5000`.
  - `ToastMessage = { id: number; text: string; action?: ToastAction }` and `ToastAction = { label: string; run: () => void }`.
- **`ToastStore`:**
  - `readonly current: Readable<ToastMessage | null>`
  - `show(text: string, action?: ToastAction): void` replaces any current toast and restarts the timer.
  - `dismiss(): void`
- **`Toast.svelte`:**
  - Props: `store: ToastStore`.
  - It renders a `role="status"` box fixed at the bottom center (`bottom: 28px`):
    - background `var(--text)`, text `var(--bg)`, weight 600;
    - radius 10 px, shadow `--shadowToast`, z-index 30.
  - An action renders a button that calls `run()` and then `dismiss()`.
- **`Dialog.svelte`:**
  - Props: `open`, `title`, `onclose`, `maxWidth = "540px"`, `children`.
  - It renders `.overlay`, then `.card` with `role="dialog"`, `aria-modal="true"` and `aria-label={title}`.
  - The header holds `h2.h` (20 px) and an `IconButton` with `label="Close"` (✕).
  - Escape calls `onclose`. Clicking the overlay does **not** close it, to avoid losing typed data.
  - When opened, it focuses the first `input` inside.

- [ ] **Step 1: Write the failing tests.**

```ts
it("auto-dismisses after 2800 ms, action toasts after 5000 ms, and a new toast restarts the timer", () => {
  vi.useFakeTimers(); const store = new ToastStore();
  store.show("Entry updated"); vi.advanceTimersByTime(2799); expect(get(store.current)?.text).toBe("Entry updated");
  vi.advanceTimersByTime(1); expect(get(store.current)).toBeNull();
  store.show("Entry deleted", { label: "Undo", run: vi.fn() }); vi.advanceTimersByTime(4999); expect(get(store.current)).not.toBeNull();
  store.show("Timer started"); vi.advanceTimersByTime(2000); expect(get(store.current)?.text).toBe("Timer started");
});
it("Undo runs the action and dismisses", async () => {
  const run = vi.fn(); const store = new ToastStore(); store.show("Entry deleted", { label: "Undo", run });
  const { getByRole, queryByRole } = render(Toast, { store });
  await user.click(getByRole("button", { name: "Undo" })); expect(run).toHaveBeenCalledOnce(); expect(queryByRole("status")).toBeNull();
});
it("Dialog is labelled, closes on Escape and the close button, and focuses the first input", async () => {
  const onclose = vi.fn();
  const { getByRole } = render(DialogHarness, { open: true, title: "Edit time entry", onclose }); // harness puts an <input> inside
  expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
  expect(document.activeElement?.tagName).toBe("INPUT");
  await user.keyboard("{Escape}"); await user.click(getByRole("button", { name: "Close" }));
  expect(onclose).toHaveBeenCalledTimes(2);
});
```

  `DialogHarness.svelte` lives in `ui/src/components/__tests__/`.
- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run each file again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): dialog and toasts"`

---

### Task 12: App shell — theme, sidebar, navigation and running pill

**Files:**
- Create: `ui/src/services/ThemeController.ts`, `ui/src/stores/{ThemeStore,NavStore,Ticker}.ts`, `ui/src/types/{nav,theme}.ts`, `ui/src/constants/{nav,theme}.ts`
- Create: `ui/src/layout/{AppShell,Sidebar}.svelte`, `ui/src/screens/PlaceholderScreen.svelte`
- Modify: `ui/src/App.svelte`
- Test: `ui/src/services/__tests__/ThemeController.test.ts`, `ui/src/stores/__tests__/ThemeStore.test.ts`, `ui/src/layout/__tests__/Sidebar.test.ts`, `ui/src/layout/__tests__/AppShell.test.ts`

**Interfaces:**
- **Navigation types and constants:**
  - `Screen = "tracker" | "calendar" | "reports" | "projects" | "settings"`.
  - `NAV_ITEMS`, in this order:
    - `{ screen: "tracker", label: "Time tracker", icon: "clock" }`
    - Calendar, Reports, Projects, Settings
  - `PLACEHOLDER_TEXT = "Coming in a later version."`
- **Theme types and constants:**
  - `ResolvedTheme = "dark" | "light"`
  - `THEME_ATTRIBUTE = "data-theme"`
  - `TOGGLE_LABEL = { dark: "Light theme", light: "Dark theme" }`
  - `DARK_QUERY = "(prefers-color-scheme: dark)"`
- **`ThemeController`:**
  - `static resolve(choice: ThemeChoice, systemDark: boolean): ResolvedTheme`
  - `static apply(root: HTMLElement, theme: ResolvedTheme): void` always sets the attribute.
- **`ThemeStore`:**
  - `constructor(api: ThemeApi, media: Pick<MediaQueryList, "matches" | "addEventListener" | "removeEventListener">, root: HTMLElement)`
  - `readonly resolved: Readable<ResolvedTheme>`
  - `readonly toggleLabel: Readable<string>`
  - `load(): Promise<void>`. If loading fails, it falls back to `system` and logs the error.
  - `toggle(): Promise<void>` saves the explicit opposite of the current resolved theme.
  - Media changes apply only while the choice is `system`.
- **`NavStore`:** `readonly screen: Writable<Screen>`, which defaults to `"tracker"`.
- **`Ticker`:** `readonly now: Readable<number>`. It ticks every 1000 ms only while subscribed.
- **`Sidebar.svelte`:**
  - Props: `screen: Screen`, `onnavigate(screen)`, `runningStartMs: number | null`, `now: number`, `themeLabel: string`, `ontoggletheme()`.
  - The logo SVG and the `Tallyhour` wordmark (`.h`, 19 px, 700) are copied from the mockup.
  - The nav buttons are 44 px tall:
    - the active one has `--soft` background, `--text` text and `aria-current="page"`;
    - the others have `--muted` text.
  - The Time tracker item shows a mono pill (`--soft` background, `--accent` text, 11 px) with `DurationText.hms(now − runningStartMs)` while running.
  - The theme toggle (`.btn`, moon icon) is pinned to the bottom, above a top border.
  - There is **no** month card.
- **`AppShell.svelte`:**
  - Props: `nav: NavStore`, `theme: ThemeStore`, `ticker: Ticker`, `runningStartMs: Readable<number | null>`, `tracker: Snippet`.
  - Layout follows the mockup:
    - the nav is `flex: 1 1 248px`, sticky, `100vh` tall;
    - `main` is `flex: 999 1 560px` with padding `28px 32px 64px` and a 20 px gap.
  - It renders the `tracker` snippet for `tracker`, and a `PlaceholderScreen` (with the nav label as `h1` and the placeholder text) for any other screen.
- **`App.svelte`** is the composition root. It creates:
  - the services;
  - `ToastStore`, `ThemeStore` (with `window.matchMedia(DARK_QUERY)` and `document.documentElement`), `NavStore` and `Ticker`;
  - `TrackerStore` and `CatalogStore` (Task 13).
  - It renders `AppShell` and `Toast`. Until Task 14, its `tracker` snippet is an empty `h1` reading `Time tracker`.

- [ ] **Step 1: Write the failing tests.**

```ts
it("resolves the theme", () => {
  expect(ThemeController.resolve("system", true)).toBe("dark");
  expect(ThemeController.resolve("system", false)).toBe("light");
  expect(ThemeController.resolve("dark", false)).toBe("dark");
});
it("follows the system until the user picks, then persists the pick", async () => {
  const api = { getTheme: vi.fn().mockResolvedValue("system"), setTheme: vi.fn().mockImplementation(async (t) => t) };
  const media = new FakeMedia(true); const root = document.createElement("html");
  const store = new ThemeStore(api, media, root); await store.load();
  expect(get(store.resolved)).toBe("dark"); expect(get(store.toggleLabel)).toBe("Light theme");
  media.fire(false); expect(root.getAttribute("data-theme")).toBe("light");
  media.fire(true); await store.toggle();
  expect(api.setTheme).toHaveBeenCalledWith("light"); expect(get(store.toggleLabel)).toBe("Dark theme");
  media.fire(true); expect(get(store.resolved)).toBe("light"); // explicit choice ignores the system
});
it("Sidebar lists the five screens, marks the active one and shows the running pill", async () => {
  const onnavigate = vi.fn();
  const { getAllByRole, getByRole, getByText, queryByText } = render(Sidebar, { screen: "tracker", onnavigate, runningStartMs: 0, now: 5_045_000, themeLabel: "Light theme", ontoggletheme: vi.fn() });
  expect(getAllByRole("button").map((b) => b.textContent?.trim())).toEqual(["Time tracker1:24:05", "Calendar", "Reports", "Projects", "Settings", "Light theme"]);
  expect(getByRole("button", { name: /Time tracker/ })).toHaveAttribute("aria-current", "page");
  await user.click(getByRole("button", { name: "Reports" })); expect(onnavigate).toHaveBeenCalledWith("reports");
  expect(getByText("1:24:05")).toBeInTheDocument(); expect(queryByText(/This month/)).toBeNull();
});
it("AppShell shows the placeholder for screens not built yet", async () => {
  const { getByRole, getByText } = render(AppShellHarness);
  await user.click(getByRole("button", { name: "Calendar" }));
  expect(getByRole("heading", { name: "Calendar" })).toBeInTheDocument();
  expect(getByText("Coming in a later version.")).toBeInTheDocument();
});
```

  - `FakeMedia` is a small test class in `ui/src/stores/__tests__/support/FakeMedia.ts`. `fire(matches)` updates `matches` and calls the listeners.
  - `AppShellHarness.svelte` builds the stores, using fakes for the APIs.
- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run each file again.** Expected: PASS. Then run `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): app shell, sidebar and theme"`

---

### Task 13: Tracker and catalog stores

**Files:**
- Create: `ui/src/stores/{TrackerStore,CatalogStore}.ts`, `ui/src/types/tracker.ts`, `ui/src/constants/{tracker,messages}.ts`
- Test: `ui/src/stores/__tests__/TrackerStore.test.ts`, `ui/src/stores/__tests__/CatalogStore.test.ts`, `ui/src/stores/__tests__/support/{FakeTrackerApi,FakeCatalogApi}.ts`

**Interfaces:**
- **Types** (`types/tracker.ts`):
  - `EntryMode = "timer" | "manual"`
  - Manual mode reuses the generated `SpanInput` (`{ date, from, to }`); there is no separate TS span type.
- **Constants:**
  - `RECENT_DAYS_STEP = 14`
  - `DEFAULT_FROM = "09:00"` and `DEFAULT_TO = "10:00"`
  - `EMPTY_DRAFT: EntryFields = { description: "", project_id: null, tag_ids: [], billable: true }`
- **`MESSAGES`** (`constants/messages.ts`) holds the copy from Global Constraints:
  - templates, as methods on a `Messages` class: `saved(duration, project)`, `added(duration)`, `projectCreated(name)`;
  - plain strings: `timerStarted`, `checkTimes`, `entryUpdated`, `entryAdded`, `entryDeleted`, `runningDiscarded`, `undo`.
- **`TrackerStore`:** `constructor(api: TrackerApi, toasts: ToastStore, clock: () => Date = () => new Date())`.
  - **Readables:**
    - `running: EntryView | null`
    - `draft: EntryFields`
    - `mode: EntryMode`
    - `manual: SpanInput` (defaults: today, `09:00`, `10:00`)
    - `recent: RecentEntries | null`
    - `weekMinutes: number`
    - `editing: EntryView | null`
  - **Loading:**
    - `load(): Promise<void>` calls `getRunning`, `listRecent(dayCount)` and `weekTotal`.
    - If an entry is running, the draft becomes `EntryForm.fieldsOf(running)` (Task 15 defines it; here use `TrackerStore.fieldsOf(view)` as a private static).
  - **Draft edits:** `setDescription(text)`, `setProject(project: ProjectView | null)`, `toggleTag(id)` and `toggleBillable()`.
    - Each updates the draft. While running, it also calls `updateRunning(draft)`.
    - `setProject` sets `billable = project.billable_default`. A `null` project keeps `billable`.
  - **Timer actions:**
    - `start()`: guarded by a private `busy` flag, so concurrent calls make one API call. It sets `running`.
    - `stop()` toasts `Saved {duration_label} on {project_name}`, clears only `draft.description`, then calls `refresh()`.
    - `discard()` toasts `Running entry discarded` and keeps the draft.
    - `continueEntry(entry: EntryView)`:
      - sets `running` and the draft to the entry's fields;
      - sets the mode to `timer`;
      - toasts `Timer started`;
      - calls `refresh()`.
  - **Manual mode:**
    - `setMode(mode)` and `setManual(patch: Partial<SpanInput>)`.
    - `addManual()`:
      - if either time fails `TimeText.isValid`, it toasts `Check the date and times` and makes no API call;
      - otherwise it calls `createEntry(draft, manual)`, toasts `Added {duration_label}`, clears the description and calls `refresh()`.
  - **Recent list and editing:**
    - `showMore()` adds 14 to `dayCount` and calls `refresh()`.
    - `refresh()` calls `listRecent(dayCount)` and `weekTotal()`.
    - `openEdit(entry)` and `closeEdit()`.
    - `saveEdit(id: number | null, fields: EntryFields, span: SpanInput, spanChanged: boolean): Promise<void>`:
      - an `id` calls `updateEntry(id, fields, spanChanged ? span : null)` and toasts `Entry updated`;
      - `null` calls `createEntry(fields, span)` and toasts `Entry added`;
      - on success it closes the dialog and calls `refresh()`.
    - `deleteEntry(entry)`:
      - calls `deleteEntry(id)`, closes the dialog and calls `refresh()`;
      - toasts `Entry deleted` with an `Undo` action, which calls `restoreEntry(fieldsOf(deleted), start, end)` and then `refresh()`.
  - **Errors:** every action catches the `AppErrorPayload`:
    - `invalid_input` from a span action toasts `Check the date and times`;
    - anything else toasts `payload.message`.
- **`CatalogStore`:** `constructor(api: CatalogApi, toasts: ToastStore)`.
  - `projects: Readable<ProjectView[]>` (the store keeps all of them; views filter archived ones)
  - `tags: Readable<TagView[]>`
  - `load()`
  - `createProject(name): Promise<ProjectView | null>` toasts `Project “{name}” created` and reloads the projects.
  - `createTag(name): Promise<TagView | null>` reloads the tags.
  - Errors toast `payload.message` and return `null`.

- [ ] **Step 1: Write the failing tests.** The fakes are classes whose every method is a `vi.fn()` with sensible defaults (`listRecent` → `{ days: [], day_count, has_more: false }`, and so on). `view({...})` builds an `EntryView` fixture.

```ts
it("load adopts the running entry's fields as the draft", async () => {
  api.getRunning.mockResolvedValue(view({ description: "Export spec", project_id: 1, tag_ids: [2], billable: true, end_utc_ms: null }));
  await store.load();
  expect(get(store.draft)).toEqual({ description: "Export spec", project_id: 1, tag_ids: [2], billable: true });
});
it("start runs once even when triggered twice", async () => {
  store.setDescription("Spec"); await Promise.all([store.start(), store.start()]);
  expect(api.startTimer).toHaveBeenCalledOnce(); expect(get(store.running)).not.toBeNull();
});
it("stop toasts the saved time and clears only the description", async () => {
  await store.setProject(PROJECT_PLATFORM); await store.toggleTag(2); await store.start();
  api.stopTimer.mockResolvedValue(view({ duration_label: "1:24", project_name: "Platform API" }));
  await store.stop();
  expect(get(toasts.current)?.text).toBe("Saved 1:24 on Platform API");
  expect(get(store.draft)).toMatchObject({ description: "", project_id: 1, tag_ids: [2] });
});
it("edits while running go to updateRunning; idle edits stay local", async () => {
  await store.setDescription("Idle"); expect(api.updateRunning).not.toHaveBeenCalled();
  await store.start(); await store.setDescription("Renamed");
  expect(api.updateRunning).toHaveBeenCalledWith(expect.objectContaining({ description: "Renamed" }));
});
it("picking a project applies its billable default; no project keeps billable", async () => {
  await store.setProject({ ...PROJECT_PLATFORM, billable_default: false }); expect(get(store.draft).billable).toBe(false);
  await store.setProject(null); expect(get(store.draft).billable).toBe(false);
});
it("manual add validates times before calling the API", async () => {
  store.setMode("manual"); store.setManual({ from: "9:3x" }); await store.addManual();
  expect(api.createEntry).not.toHaveBeenCalled(); expect(get(toasts.current)?.text).toBe("Check the date and times");
  store.setManual({ date: "2026-12-11", from: "09:00", to: "10:00" }); api.createEntry.mockResolvedValue(view({ duration_label: "1:00" }));
  await store.addManual();
  expect(api.createEntry).toHaveBeenCalledWith(expect.anything(), { date: "2026-12-11", from: "09:00", to: "10:00" });
  expect(get(toasts.current)?.text).toBe("Added 1:00");
});
it("continue switches to timer mode and toasts", async () => {
  store.setMode("manual"); await store.continueEntry(view({ id: 5, description: "Spec" }));
  expect(api.continueEntry).toHaveBeenCalledWith(5); expect(get(store.mode)).toBe("timer");
  expect(get(toasts.current)?.text).toBe("Timer started");
});
it("delete offers Undo that restores the same times", async () => {
  const gone = view({ id: 9, start_utc_ms: 1000, end_utc_ms: 61000, description: "Spec" }); api.deleteEntry.mockResolvedValue(gone);
  await store.deleteEntry(gone); get(toasts.current)!.action!.run();
  await vi.waitFor(() => expect(api.restoreEntry).toHaveBeenCalledWith(expect.objectContaining({ description: "Spec" }), 1000, 61000));
});
it("saveEdit sends the span only when it changed", async () => {
  await store.saveEdit(4, FIELDS, SPAN, false); expect(api.updateEntry).toHaveBeenLastCalledWith(4, FIELDS, null);
  await store.saveEdit(4, FIELDS, SPAN, true); expect(api.updateEntry).toHaveBeenLastCalledWith(4, FIELDS, SPAN);
});
it("show more asks for 28 days", async () => { await store.load(); await store.showMore(); expect(api.listRecent).toHaveBeenLastCalledWith(28); });
it("API errors become toasts", async () => {
  api.startTimer.mockRejectedValue({ code: "database", message: "database error: locked" });
  await store.start(); expect(get(toasts.current)?.text).toBe("database error: locked");
});
// CatalogStore
it("createProject toasts and reloads; duplicates toast the message", async () => { /* … "Project “Research” created"; then a rejected duplicate_name → message toast, returns null */ });
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** both stores.
- [ ] **Step 4: Run each file again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): tracker and catalog stores"`

---

### Task 14: Tracker screen — timer bar and manual mode

**Files:**
- Create: `ui/src/screens/tracker/{TrackerScreen,TimerBar,ProjectPopover,TagPopover,ManualFields}.svelte`
- Modify: `ui/src/App.svelte` (the `tracker` snippet renders `TrackerScreen`, and the shell's `runningStartMs` derives from `tracker.running`)
- Test: `ui/src/screens/tracker/__tests__/{TimerBar,TrackerScreen}.test.ts`

**Interfaces:**
- Consumes `TrackerStore`, `CatalogStore`, `Ticker`, `Popover`, `DatePicker`, `TimeField`, `Segmented`, `Button`, `IconButton`, `Icon`, `DurationText` and `TimeText`.
- **`TrackerScreen.svelte`:**
  - Props: `tracker`, `catalog`, `ticker`.
  - Header row: `h1.h` (24 px) `Time tracker` on the left; on the right, `.lbl` `This week` followed by a mono (15 px, `--text`) live total.
    - Live total = `weekMinutes + floor((now − running.start_utc_ms) / 60000)` when running, formatted with `DurationText.hm`.
  - Then `TimerBar`, an `h2.h` (16 px) `Recent entries`, and the Task 15 list (a placeholder `div` until then).
- **`TimerBar.svelte`** is one `.card` row, in mockup order, with `flex-wrap`, an 8 px gap and padding `10px 10px 10px 14px`:
  1. A description input with `aria-label` and placeholder `What are you working on?`, transparent, 15 px.
     - The `change` event calls `setDescription`.
     - Enter calls `setDescription` and then, if idle and in timer mode, `start()`.
  2. The project trigger: a borderless `.btn` with a dot (`--line` when there is no project), the project name in 600 weight (`Project` in `--muted` when none) and a chevron. It opens `ProjectPopover`.
  3. The tag trigger: a borderless `.btn` with `aria-label="Tags"`, the tag icon and the count (`--accent` when above 0, otherwise `--muted` and empty). It opens `TagPopover`.
  4. The billable toggle: a borderless `.btn` reading `$`, with `aria-label="Billable"`, `aria-pressed`, color `--accent` or `--muted`, 16 px, 700.
  5. Timer mode only:
     - the mono clock at 22 px, 600 weight, `min-width: 112px`, right-aligned, showing `DurationText.hms(now − start)` (or `0:00:00` when idle);
     - `Button` `primary` `Start` with `min-width: 96px`, which becomes `stop` `Stop` while running;
     - while running, an `IconButton` `Discard running entry` with the trash icon.
  6. Manual mode only: `ManualFields`.
  7. `Segmented` with `appearance="icon"`, `ariaLabel="Entry mode"` and the options `Timer mode`/clock and `Manual entry mode`/list.
- **`ProjectPopover.svelte`:**
  - Props: `open`, `onclose`, `projects: ProjectView[]` (non-archived only), `selectedId`, `onpick(project | null)`, `oncreate(name)`.
  - Card width 320 px, holding:
    - a search input, `Find or create project…`;
    - a `No project` row (`--muted`);
    - the filtered list: dot plus name in 600 weight, with a `--soft` background when selected;
    - `+ Create “{query}”` (`--accent`, 600, with a top border), only when the trimmed query is non-empty and matches no project name exactly (case-insensitive).
  - Picking or creating closes the popover and clears the query.
  - The mockup's `+ New project…` row is left out: the Project dialog arrives in plan 3.
- **`TagPopover.svelte`:**
  - Props: `open`, `onclose`, `tags`, `selectedIds`, `ontoggle(id)`, `oncreate(name)`.
  - Card width 260 px, holding:
    - tag rows with a ✓ column and `--soft` when on;
    - below a top border, a `New tag` input and an `Add` `.btn`. Enter in the input also adds.
  - Creating calls `catalog.createTag`, then `tracker.toggleTag(id)` if the tag is not already selected, then clears the input.
- **`ManualFields.svelte`:**
  - Props: `tracker`.
  - Holds `DatePicker` (`ariaLabel="Date"`), `TimeField` `From`, `.lbl` `to`, `TimeField` `To`, and the mono duration (17 px, 600, `min-width: 52px`).
    - The duration is `TimeText.spanMinutes`, formatted with `hm`, or `–` when invalid.
  - Then `Button` `primary` `Add`, which calls `tracker.addManual()`.

- [ ] **Step 1: Write the failing tests.** Render `TrackerScreen` with real stores over the fake APIs. Use fake timers with system time `2026-12-11T10:24:05` local.

```ts
it("idle bar shows 0:00:00 and starts with Enter", async () => {
  const { getByRole, getByText } = renderScreen();
  expect(getByText("0:00:00")).toBeInTheDocument();
  await user.type(getByRole("textbox", { name: "What are you working on?" }), "Spec{Enter}");
  expect(trackerApi.startTimer).toHaveBeenCalledWith(expect.objectContaining({ description: "Spec" }));
});
it("a running entry loaded at start-up shows elapsed time from its start, Stop and Discard", async () => {
  trackerApi.getRunning.mockResolvedValue(view({ start_utc_ms: Date.now() - 5_045_000, end_utc_ms: null }));
  const { findByText, getByRole } = renderScreen();
  expect(await findByText("1:24:05")).toBeInTheDocument();
  expect(getByRole("button", { name: "Stop" })).toBeInTheDocument();
  expect(getByRole("button", { name: "Discard running entry" })).toBeInTheDocument();
});
it("This week adds the running minutes live", async () => {
  trackerApi.weekTotal.mockResolvedValue({ minutes: 1820 });
  trackerApi.getRunning.mockResolvedValue(view({ start_utc_ms: Date.now() - 84 * 60_000, end_utc_ms: null }));
  const { findByText } = renderScreen(); expect(await findByText("31:44")).toBeInTheDocument();
});
it("project popover offers create only without an exact match", async () => {
  const { getByRole, queryByRole, getByPlaceholderText } = renderScreen();
  await user.click(getByRole("button", { name: /Project/ }));
  await user.type(getByPlaceholderText("Find or create project…"), "Res");
  await user.click(getByRole("button", { name: "+ Create “Res”" }));
  expect(catalogApi.createProject).toHaveBeenCalledWith("Res");
  await user.click(getByRole("button", { name: /Res/ }));
  await user.type(getByPlaceholderText("Find or create project…"), "platform api");
  expect(queryByRole("button", { name: /\+ Create/ })).toBeNull();
});
it("tag popover toggles a tag and shows the count", async () => {
  const { getByRole } = renderScreen();
  await user.click(getByRole("button", { name: "Tags" })); await user.click(getByRole("button", { name: /backend/ }));
  expect(getByRole("button", { name: "Tags" })).toHaveTextContent("1");
});
it("manual mode shows the span and adds it", async () => {
  const { getByRole, getByText } = renderScreen();
  await user.click(getByRole("button", { name: "Manual entry mode" }));
  expect(getByText("1:00")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Add" }));
  expect(trackerApi.createEntry).toHaveBeenCalledWith(expect.anything(), { date: "2026-12-11", from: "09:00", to: "10:00" });
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement** the five components and wire them into `App.svelte`.
- [ ] **Step 4: Run each file again.** Expected: PASS. Then run `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): time tracker bar and manual mode"`

---

### Task 15: Recent entries and the entry dialog

**Files:**
- Create: `ui/src/screens/tracker/{RecentEntries,EntryRow,EntryDialog}.svelte`, `ui/src/services/EntryForm.ts`
- Modify: `ui/src/screens/tracker/TrackerScreen.svelte`, `ui/src/stores/TrackerStore.ts` (use `EntryForm.fieldsOf` in place of the private static)
- Test: `ui/src/services/__tests__/EntryForm.test.ts`, `ui/src/screens/tracker/__tests__/{RecentEntries,EntryDialog}.test.ts`

**Interfaces:**
- **`EntryForm`:**
  - `EntryFormState = { description: string; projectId: number | null; tagIds: number[]; billable: boolean; date: string; from: string; to: string }`, defined in `types/tracker.ts`.
  - `static fieldsOf(view: EntryView): EntryFields`
  - `static fromEntry(view: EntryView): EntryFormState`
  - `static blank(date: string, from: string, to: string, projectId: number | null, billable: boolean): EntryFormState` is the "Add time" mode, used by the calendar in plan 6.
  - `static fields(state): EntryFields`
  - `static span(state): SpanInput`
  - `static spanChanged(state, original: EntryView | null): boolean` compares date, from and to (always `true` for a new entry).
- **`RecentEntries.svelte`:**
  - Props: `tracker`.
  - It renders one `.card` per day:
    - the header: `--raise` background, 13 px, the day label in 600 weight, then `.lbl` `Total` with the mono total;
    - one `EntryRow` per entry.
  - With no days, it shows the empty card: `No time in the last {day_count} days. Start the timer or add time by hand.`
  - The `.btn` `Show 14 more days` is centered and shown **only when `has_more`**. The mockup shows it always; hiding it avoids a button that does nothing.
- **`EntryRow.svelte`:**
  - Props: `entry`, `oncontinue`, `onedit`, `ondelete`.
  - The row has a top border, contents in mockup order:
    - a description button (`(no description)` in `--muted` when empty) that opens the edit dialog;
    - a 170 px project cell: dot plus name in the project color, 600 weight, with ellipsis;
    - a 90 px tags cell (`tag_names.join(", ")`, 12 px, `--muted`);
    - `$` (`--accent` or `--muted`, with `aria-label` `Billable` or `Not billable`);
    - a range button (mono, `--muted`, 112 px) that also opens edit;
    - the duration (mono, 600, 52 px, right-aligned);
    - the `IconButton`s `Continue this entry`, `Edit entry` and `Delete entry`.
- **`EntryDialog.svelte`:**
  - Props: `entry: EntryView | null`, `initial: EntryFormState`, `projects: ProjectView[]`, `tags: TagView[]`, `onsave(fields, span, spanChanged)`, `ondelete()`, `onclose()`.
  - It uses `Dialog`, titled `Edit time entry` when `entry` is set and `Add time` otherwise. The fields:
    - `Description` input, placeholder `What did you work on?`;
    - `Project` `Picker` (full width; searchable above 6 items). Its items are `No project` (muted) plus the non-archived projects plus the entry's own archived project, with a separator before the first project. Picking one sets `billable` to its `billable_default`.
    - `Tags` as `.btn` chips, 34 px: on uses `--accent`/`--accentInk`, off uses `--panel`/`--text`;
    - a row holding `Date` (`DatePicker`), `From` and `To` (`TimeField`, 92 px) and the live mono duration (18 px);
    - a `Billable` `Checkbox`.
  - Buttons: `Save` (primary, `flex: 1`), `Cancel`, and `Delete` (`--danger` text, edit mode only).
  - Save calls `onsave(EntryForm.fields, EntryForm.span, EntryForm.spanChanged)`.
- **`TrackerScreen`** renders `EntryDialog` while `tracker.editing` is set. Its callbacks are `tracker.saveEdit`, `tracker.deleteEntry` and `tracker.closeEdit`.

- [ ] **Step 1: Write the failing tests.**

```ts
it("EntryForm detects span changes and maps fields", () => {
  const e = view({ id: 3, description: "Spec", project_id: 1, tag_ids: [2], billable: true, date: "2026-12-11", from: "09:00", to: "11:00" });
  const s = EntryForm.fromEntry(e);
  expect(EntryForm.spanChanged(s, e)).toBe(false);
  expect(EntryForm.spanChanged({ ...s, to: "11:30" }, e)).toBe(true);
  expect(EntryForm.fields(s)).toEqual({ description: "Spec", project_id: 1, tag_ids: [2], billable: true });
  expect(EntryForm.spanChanged(s, null)).toBe(true);
});
it("lists day groups with totals and row details", () => {
  const { getByText, getAllByRole } = renderList(RECENT_FIXTURE); // Today · Fri, Dec 11 (2 rows), Thu, Dec 10 (1 row)
  expect(getByText("Today · Fri, Dec 11")).toBeInTheDocument(); expect(getByText("4:30")).toBeInTheDocument();
  expect(getAllByRole("button", { name: "Continue this entry" })).toHaveLength(3);
  expect(getByText("09:00 – 11:00")).toBeInTheDocument();
});
it("empty state, and show more only when has_more", () => {
  const empty = renderList({ days: [], day_count: 14, has_more: false });
  expect(empty.getByText("No time in the last 14 days. Start the timer or add time by hand.")).toBeInTheDocument();
  expect(empty.queryByRole("button", { name: "Show 14 more days" })).toBeNull();
});
it("continue and delete call the store", async () => { /* click Continue this entry → trackerApi.continueEntry(id); Delete entry → deleteEntry(id) and an "Entry deleted" toast with Undo */ });
it("edit dialog: description-only change keeps span unchanged", async () => {
  const onsave = vi.fn();
  const { getByRole, getByLabelText } = render(EntryDialog, { entry: E, initial: EntryForm.fromEntry(E), projects: PROJECTS, tags: TAGS, onsave, ondelete: vi.fn(), onclose: vi.fn() });
  expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
  await user.clear(getByLabelText("Description")); await user.type(getByLabelText("Description"), "Renamed");
  await user.click(getByRole("button", { name: "Save" }));
  expect(onsave).toHaveBeenCalledWith(expect.objectContaining({ description: "Renamed" }), expect.anything(), false);
});
it("edit dialog: changing To updates the duration and marks the span changed", async () => {
  /* type 1130 into To, blur → shows "2:30"; Save → third argument true */
});
it("edit dialog: picking a project applies its billable default; Add mode has no Delete", async () => {
  /* pick Research (billable_default false) → Billable checkbox unchecked; render with entry null → title "Add time", no Delete */
});
```

- [ ] **Step 2: Run each file.** Expected: FAIL.
- [ ] **Step 3: Implement**, and switch `TrackerStore` to `EntryForm.fieldsOf`.
- [ ] **Step 4: Run each file again.** Expected: PASS. Re-run `pnpm test ui/src/stores/__tests__/TrackerStore.test.ts`. Expected: PASS.
- [ ] **Step 5: Commit.** `git add -A && git commit -m "feat(ui): recent entries and entry dialog"`

---

### Task 16: Mock backend, visual check and real-app smoke test

**Files:**
- Create: `ui/src/dev/MockBackend.ts`, `ui/src/dev/installMock.ts`
- Modify: `ui/src/main.ts`
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- **`MockBackend`:**
  - `class MockBackend { constructor(now: () => number); handle(cmd: string, args: Record<string, unknown>): unknown }` is an in-memory implementation of every command in Task 6, returning the same view-model shapes.
  - The seed follows the mockup's `seed()`:
    - the 5 projects (Platform API `#4C8DFF`, Dashboard UI `#F28C38`, Billing migration `#A77BF3`, Meetings `#8A949B`, Research `#2BB3A3`, not billable);
    - the tags `backend`, `frontend`, `team`, `reading` and `bugfix`;
    - weekday entries for the last 20 days;
    - a running entry `Export spec for salary report` on Platform API with tag `backend`, started 84 minutes ago.
  - It uses the browser's local time; this is dev-only code.
- **`installMock(): void`** calls `mockIPC((cmd, args) => backend.handle(cmd, args))`.
- **`main.ts`:**

```ts
if (import.meta.env.MODE === "mock") (await import("./dev/installMock")).installMock();
```

  This runs before `mount`. The dynamic import keeps the mock out of production builds.

- [ ] **Step 1: Write the failing test.**

```ts
it("serves the tracker commands consistently", () => {
  const b = new MockBackend(() => new Date(2026, 11, 11, 10, 24).getTime());
  expect((b.handle("get_running", {}) as EntryView).description).toBe("Export spec for salary report");
  const stopped = b.handle("stop_timer", {}) as EntryView;
  expect(stopped.duration_label).toBe("1:24");
  const recent = b.handle("list_recent", { days: 14 }) as RecentEntries;
  expect(recent.days[0].label.startsWith("Today · ")).toBe(true);
});
```

- [ ] **Step 2: Run it.** `pnpm test ui/src/dev/__tests__/MockBackend.test.ts`. Expected: FAIL.
- [ ] **Step 3: Implement** it. Then run the test again. Expected: PASS.
- [ ] **Step 4: Check the bundle.**
  - Run `pnpm vite build && grep -rl "Export spec for salary report\|MockBackend" ui/dist`.
  - Expected: no output; the mock is not in the bundle.
- [ ] **Step 5: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900.
  3. Take screenshots and compare them with `docs/images/preview-tracker-dark.png` and the mockup, in this order:
     - dark tracker, running;
     - light theme (toggle);
     - project popover with a query;
     - tag popover;
     - manual mode with the date picker open;
     - the edit dialog;
     - the `Entry deleted` toast;
     - a placeholder screen.
  4. Fix any spacing, color or copy that deviates, and re-run the affected component tests.
  5. Check `list_network_requests`. Expected: no request leaves `localhost`, so no Google Fonts.
  6. Stop the dev server.
- [ ] **Step 6: Smoke-test the real app.**
  1. Run `free -m`. Expected: at least 3 GB available.
  2. In the background, run `TALLYHOUR_DATA_DIR=$(mktemp -d) pnpm tauri dev`. Note the folder.
  3. Expected:
     - the window opens, titled `Tallyhour`;
     - the dark tracker shows the empty state;
     - `<dir>/tallyhour.db` exists;
     - `sqlite3 -readonly <dir>/tallyhour.db "SELECT MAX(version) FROM schema_version"` prints `1` (a read-only query).
  4. Launch it a second time. Expected: no second window; the first one is focused (single-instance).
  5. chrome-devtools cannot drive the WebKitGTK window. Ask the owner to run this one-minute check in that window, and record the result in the task report:
     1. Type a description and press Start.
     2. Wait 1 minute.
     3. Close the window.
     4. Run `pnpm tauri dev` again with the same `TALLYHOUR_DATA_DIR`.
     5. The clock continues from the original start.
     6. Stop: a toast reads `Saved 0:01 on No project`, and the entry appears under `Today · …`.
     7. Edit it.
     8. Delete it, then Undo.
     9. Toggle the theme, restart, and check the theme persisted.
  6. Stop the background process.
- [ ] **Step 7: Run the final checks, one at a time.**
  - `pnpm lint`
  - `pnpm lint:rust`
  - `pnpm types:check`

  Expected: all clean. Do not run the whole test suites locally; CI runs them.
- [ ] **Step 8: Commit.** `git add -A && git commit -m "feat(ui): mock backend for browser checks; visual fixes"`
