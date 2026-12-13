# Tallyhour Plan 7: Tray, Idle Prompt and Reminders — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Show the running timer in the GNOME top bar and the macOS menu bar with the mockup's minimal tray menu, keep the app alive in the tray when its window closes, ask about idle time when the user comes back, and send the start reminder and the long-timer warning as system notifications.

**Architecture:**
- **One Rust tick loop, pure at its core.** A background thread wakes every second, reads a `TrackingSnapshot` (the running entry plus `TrackingSettings`; reads only) and the system idle time, and hands both to `TrackingLoop::tick`, a pure, clock-injected state machine. The tick returns tray changes, notices and at most one finished idle period. The thread (`TrackingRunner`) applies them through four small traits (`IdleSource`, `Notifier`, `TrayView`, `UiSignal`) plus `SnapshotSource`, so every rule is tested with fakes and only thin adapters touch the OS.
- **Reading the database each tick** means the tray, reminders and idle watch follow every change wherever it came from (tracker, calendar, tray, a later import or restore) with no hook in each command. Cost: one indexed read per second. Nothing is written per second (spec 6.5).
- **Idle periods** go into an `IdleInbox` (managed state), are announced to the UI by an `idle-prompt` event (the main window is shown and focused), and are resolved by `resolve_idle(choice)`, which refuses a period whose entry is no longer the running one. Tray Start/Stop emit `timer-changed`, and the UI reloads the tracker and the open views.
- The UI gets an `IdleStore`, an `IdleDialog` (the mockup's), a `TimerSync`, an `EventWiring` for the two backend events, Ctrl+Q, the Settings "Preview the idle prompt" button, and dev-mock support.

**Tech Stack:** as plans 2–6 (Rust 1.98.1, Tauri 2.13.1, ts-rs 12, chrono, Svelte 5.61 runes, Vite 8, Vitest 5 + Testing Library). New, exact-pinned, versions verified on the crates.io index on 2026-12-13:
- `tauri` gains the `tray-icon` feature (same `=2.13.1`).
- `tauri-plugin-notification = "=2.8.1"` (needs `tauri ^2.12`, `notify-rust ^4.18`, `zbus ^5`).
- Linux only: `zbus = "=5.19.0"` (latest 5.x, the major the notification plugin already uses, so no second D-Bus stack; same pin as Dropify).
- macOS only: `objc2-core-graphics = { version = "=0.3.2", default-features = false, features = ["std", "CGEventSource", "CGEventTypes"] }` (from the objc2 0.6 family that Tauri already uses on macOS).

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`, sections:
- 1, "What success looks like": the running timer is always visible in the top bar and survives closing the window.
- 2: the tray goal; non-goal "Global hotkey"; anti-goal "A crowded tray menu".
- 5: the top bar and menu bar, with no global hotkey.
- 6.4: tray, idle, reminders; single instance; closing hides to the tray; quit only from the tray or Cmd/Ctrl+Q.
- 6.5: the start-up long-timer check.
- 6.6: the Idle prompt dialog.
- 7.5: the Tracking switches.
- 12: tray and top bar.
- 13: tracking helpers.
- 17: closing keeps the app in the tray.

Visual sources: `docs/mockup/tray.dc.html` (whole file), and in `docs/mockup/app.dc.html` the `IDLE DIALOG` block (lines 477–489), the Tracking card (lines 356–363) and the logic in `idle` (lines 1121–1126).

**Plan series:** plan 7 of 9. Starts from `main` after plans 5 (Exports) and 6 (Calendar) are merged. From plan 6 it uses:
- `ViewReloader` (`reload(): void`, which reloads Reports and Calendar);
- `TrackerStore(api, toasts, onchange, clock)`, whose `onchange` fires after timer actions;
- `CatalogSync(catalog, tracker, onchange)`;
- the `App.svelte` wiring, where `views` is the `ViewReloader`.

Keep all of plan 5's and plan 6's changes in `App.svelte`, `AppShell` and `SettingsScreen`. Out of scope: Clockify import and backup (plan 8), packaging and the `.deb` dependency on the AppIndicator library (plan 9; see the hand-over note at the end).

## Decisions (spec readings, recorded for the owner)

- **D1. No autostart, no end-of-day reminder, no global shortcut, no recent entries in the tray.** Spec 7.5 lists no autostart switch. Spec 13 names only the start reminder and the long-timer warning. A global hotkey is a non-goal. Spec 12 and the "crowded tray" anti-goal fix the menu to the primary action.
- **D2. No new settings and no migration.** `TrackingSettings` has held all seven tracking fields since plan 1, and `SettingsForm` and `TrackingCard` show them since plan 3. Settings are one JSON blob read with `#[serde(default)]`, which is already the migration path if a later plan adds a field.
- **D3. The start-up long-timer "prompt" (6.5) is the notification of spec 13.** The warning state lives in memory, so after a restart the first tick fires it for an entry already over N hours.
- **D4. "Remove the idle time and keep going" moves the running entry's start forward by the time away,** as the mockup's `idle.discard` does. It stays one entry. "Remove it and stop the timer" stops the entry at the moment the idle period began (mockup `stopTimer(now − idle)`). If the whole entry was idle, the entry is discarded instead of saving a zero-length entry.
- **D5. Idle source.** On Linux, a direct `zbus` call to `org.gnome.Mutter.IdleMonitor.GetIdletime` (spec 13; the compositor answers it on both X11 and Wayland sessions). On macOS, `CGEventSourceSecondsSinceLastEventType(CombinedSessionState, kCGAnyInputEventType)` (spec 13's "system idle time").
  - Rejected: the `user-idle` crate. On Linux it reads X11's XScreenSaver extension, which reports nothing useful under Wayland and adds a libXss build dependency.
  - Rejected: `org.freedesktop.ScreenSaver.GetSessionIdleTime`, which GNOME does not implement.
  - Limits: outside GNOME (KDE, Sway, no session bus) the source answers `None` and no idle prompt appears. One check still works there: a gap of at least N minutes between two ticks (suspend, lid closed) counts as away time, so sleeping with a running timer is always asked about.
- **D6. The prompt shows and focuses the main window** (the user is back at the machine), even when the window was closed to the tray.
- **D7. Start reminder:**
  - it fires at most once per local date, Monday to Friday, at the first tick within `[HH:MM, HH:MM + 120 min)`, so a laptop that wakes at 09:45 still reminds;
  - if a timer is running at that tick, the day counts as handled and no reminder follows later that day;
  - the window does not wrap past midnight.
- **D8. "Show the running timer in the top bar" off** removes only the title (`● 1:24:05`). The icon and the menu stay, and the menu header still shows the time.
- **D9. The tray icon is drawn in code**, so no binary asset is added. It is a 32×32 ring with a short hand, as in the mockup's "Hourly tracker icon". It is light (`#F2F4F5`) on Linux, where Ubuntu's top bar is dark in both themes, and a black template image on macOS, which adapts to the menu bar.
- **D10. Quit.** On macOS, Cmd+Q comes from Tauri's default app menu. On Linux, the UI catches Ctrl+Q and calls `quit_app`. A Dock click on macOS (`RunEvent::Reopen`) shows the hidden window again. Relaunching the app on any platform shows it too (single instance, already wired).

## Global Constraints

- **All plan 1–6 Global Constraints still apply:**
  - toolchain 1.98.1 and exact pins;
  - entry minutes rounded half up;
  - no native `<select>`, date or time controls;
  - Svelte 5 runes; callback props named `on<event>`; stores expose `Readable`s;
  - snake_case command arguments;
  - ts-rs export with `TS_RS_LARGE_INT = "number"`; generated files are committed and never edited by hand;
  - Rust is the authority for figures and copy built from data, and only the dev mock duplicates its rules (ruling F12, with the class comment).
- **Memory-limited machine** (hard rule):
  - Rust: one test file per command, `cargo test -p <crate> --test <file> -- --test-threads=1`. `.cargo/config.toml` keeps `jobs = 2`.
  - UI, from the repo root: `npx vitest run --config ui/vite.config.ts <one-test-file> --no-file-parallelism`.
  - Never a whole suite; CI runs the suites.
  - Run `free -m` before the first Tauri compile of a session, and stop if less than 3 GB is available.
- **Clean code** (hard rule):
  - Rust: one responsibility per file; types in `types/`, constants in `constants/`, logic in `impl` blocks, OS adapters only in `platform/`, traits in `ports/`, test fakes in `tests/support/fakes.rs`.
  - TypeScript: types in `types/`, constants in `constants/`, helpers as class methods.
  - No duplicated logic.
- **Time is injected:**
  - `TrackingLoop`, `IdleWatch`, `StartReminder`, `LongTimerWatch`, the mappers and `TrackingRunner::step` take `now_ms` (and a local `NaiveDateTime` where wall-clock time matters);
  - only `TrackingRunner::spawn` and the commands read the clock (`Now::system()` / `Clock::now_ms()`);
  - tests use `support::utc(...)` and `FixedOffsetZone`.
- **Tick:** `TICK_MS = 1000`. The idle threshold is `idle_minutes × 60_000` ms. The long-timer threshold is `long_timer_hours × 3_600_000` ms. Elapsed time in the tray is `now − start`, whole seconds floored, never negative, formatted `H:MM:SS` (same rule as the UI's `DurationText.hms`).
- **Copy.** Exact; from the mockup unless marked *plan*:
  - Tray title while tracking: `● 1:24:05`. While idle, no title, only the icon.
  - Tooltip *plan*: `Tallyhour · 1:24:05` while tracking, `Tallyhour` while idle.
  - Tracking menu, in order:
    - header line 1: the description, or `(no description)` (the existing `NO_DESCRIPTION`), disabled;
    - header line 2: `● Platform API · 1:24:05` (project name, `SUBTITLE_SEPARATOR`, elapsed), disabled;
    - separator; `■  Stop timer`; separator; `Open Tallyhour`; `Quit`.
  - Idle menu: `▶  Start timer`; separator; `Open Tallyhour`; `Quit`.
  - Idle dialog:
    - aria label `You were away`;
    - title `You were away for 12 min`;
    - body `Your computer was idle since 14:20 while the timer was running on Platform API. What should happen to that time?`;
    - buttons `Keep the time` (primary), `Remove the idle time and keep going`, `Remove it and stop the timer`;
    - toast after removing: `Removed 12 min of idle time`;
    - after stopping: the existing `MESSAGES.saved(duration, project)`, or `MESSAGES.runningDiscarded` when the whole entry was idle.
  - Away label *plan*: `12 min` under an hour, `1 h 30 min`, or `2 h` when the minutes are zero. Since label: `14:20` when it is the same local date as the return, otherwise `Tue, Dec 8 18:05` (`DateLabels::weekday_day` + `TIME_FORMAT`).
  - Settings button: `Preview the idle prompt`. Its sample is 12 min since now − 12 min, on the running entry's project, or `your last project` when none runs.
  - Notices *plan*:
    - start reminder: title `Time to start tracking`, body `It's past 09:30 and no timer is running.`;
    - long timer: title `Timer still running`, body `The timer on Platform API has run for 10:00. Stop it if you forgot.` (`H:MM`, `DurationFormat::hm`).
  - Stale idle answer *plan* (an `invalid_input` error, toasted as its message): `The timer changed since you were away, so nothing was removed`.
- **Events and commands:**
  - events `timer-changed` (no payload) and `idle-prompt` (payload `IdlePromptView`);
  - commands `pending_idle() -> Option<IdlePromptView>`, `resolve_idle(choice: IdleChoice) -> Option<EntryView>`, `quit_app()`.

## Review Focus

1. **The laptop sleeps overnight with a timer running.**
   - Expected: on wake, the prompt asks about the whole sleep (since = the last tick before sleep), even on a desktop where the idle source answers `None`. A short scheduling hiccup (a few seconds) never prompts.
   - Tests: Tasks 3 and 6.
2. **The prompt is answered after the timer changed.** For example, the user stopped the timer from the tray while the dialog was open, or started another entry.
   - Expected: nothing is removed from any entry, a toast says so, and the UI reloads. A second away period while a prompt is open is not stacked.
   - Tests: Tasks 4, 6 and 10.
3. **"Remove it and stop the timer" when the idle period covers the whole entry,** or began before the entry started.
   - Expected: no zero-length or negative entry, and the entry is discarded. "Keep going" never moves the start past the return time.
   - Test: Task 4.
4. **Reminder edges:**
   - weekend: no reminder;
   - woke at 09:45, or launched at 11:29: one reminder;
   - launched at 11:31: none;
   - a timer running at 09:30 that is stopped at 09:40: none;
   - a second tick in the same minute: none;
   - next weekday: one again.
   - The long-timer warning fires once per entry, and again after a restart for an entry already over the limit.
   - Test: Task 5.
5. **The window is closed to the tray, then the timer is stopped or started from the tray.**
   - Expected: on reopening, the tracker shows the true state, not a stale running clock. A timer started in the UI reaches the tray title within a second.
   - Tests: Tasks 6, 10 and 11.

---

## File structure

```
crates/tallyhour-core/
  src/duration.rs                    + DurationFormat::hms, ::minutes_of; TimeEntry::minutes uses minutes_of
  src/constants/mod.rs               + MILLIS_PER_SECOND, SECONDS_PER_MINUTE
  tests/duration.rs
crates/tallyhour-store/
  src/repos/entries.rs               + EntryRepo::latest_finished
  tests/entries.rs
src-tauri/
  Cargo.toml, ../Cargo.toml          deps (tray-icon, notification, zbus [linux], objc2-core-graphics [macos])
  src/lib.rs                         + pub mod ports, platform; build().run(..) for Reopen
  src/constants/mod.rs               tray, idle, reminder, event constants
  src/types/tray_model.rs            TrayModel, TrayMenu, TrayChange
  src/types/idle_period.rs           IdlePeriod (internal)
  src/types/idle_prompt_view.rs      IdlePromptView (ts)
  src/types/idle_choice.rs           IdleChoice (ts)
  src/types/notice.rs                Notice
  src/types/tracking_snapshot.rs     TrackingSnapshot
  src/types/tick.rs                  TickInput, TickOutput
  src/types/runner_parts.rs          RunnerParts (the trait objects)
  src/types/entry_fields.rs          + EntryFields::blank
  src/views/tray_model_mapper.rs     running entry -> TrayModel
  src/views/tray_diff.rs             previous + next model -> Vec<TrayChange>
  src/views/idle_prompt_mapper.rs    IdlePeriod -> IdlePromptView
  src/views/notice_factory.rs        Notice copy
  src/services/timer_service.rs      + start_last (tray Start)
  src/services/idle_watch.rs         IdleWatch
  src/services/idle_inbox.rs         IdleInbox
  src/services/idle_service.rs       IdleService::resolve
  src/services/start_reminder.rs     StartReminder
  src/services/long_timer_watch.rs   LongTimerWatch
  src/services/tracking_loop.rs      TrackingLoop::tick
  src/services/tracking_snapshot_service.rs
  src/ports/{mod,idle_source,notifier,tray_view,ui_signal,snapshot_source}.rs
  src/platform/{mod,system_idle,mutter_idle,mac_idle,no_idle,tauri_notifier,state_snapshots,
                tray_glyph,tray_menu_builder,tauri_tray,tauri_ui_signal}.rs
  src/app/tracking_runner.rs         TrackingRunner (step, spawn)
  src/app/window_policy.rs           show_main, hide on close, Reopen
  src/app/tray_actions.rs            tray menu clicks
  src/app/app_builder.rs             notification plugin, inbox, tray, runner, window events
  src/app/command_registry.rs        + pending_idle, resolve_idle, quit_app
  src/commands/{idle,app_control}.rs
  tests/{tray_model,idle_watch,idle_service,reminders,tracking_runner,tray_glyph,timer_service,ipc}.rs
  tests/support/{mod.rs (+ running_view, Ipc manages IdleInbox), fakes.rs}
ui/src/
  types/generated/{IdlePromptView,IdleChoice}.ts
  types/api.ts (+ IdleApi, EventsApi, AppControlApi)  types/idle.ts (IdleState)  types/mock.ts (+ MockHooks)
  constants/commands.ts  constants/events.ts  constants/idle.ts
  services/{IdleService,BackendEvents,AppControlService,IdleSample,QuitShortcut}.ts
  stores/{IdleStore,TimerSync,EventWiring}.ts
  screens/idle/IdleDialog.svelte
  screens/settings/TrackingCard.svelte (+ preview button)  SettingsScreen.svelte (+ onpreviewidle)
  App.svelte
  dev/MockIdle.ts  dev/MockBackend.ts  dev/installMock.ts
  stores/__tests__/support/{FakeIdleApi,FakeEventsApi}.ts
```

---

### Task 1: Tray model and its changes (pure)

**Files:**
- Modify: `crates/tallyhour-core/src/duration.rs`, `crates/tallyhour-core/src/constants/mod.rs`, `crates/tallyhour-core/src/types/entry.rs` (`minutes` calls `DurationFormat::minutes_of`), `src-tauri/src/constants/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/views/mod.rs`, `src-tauri/tests/support/mod.rs` (+ `running_view`)
- Create: `src-tauri/src/types/tray_model.rs`, `src-tauri/src/views/tray_model_mapper.rs`, `src-tauri/src/views/tray_diff.rs`
- Test: `crates/tallyhour-core/tests/duration.rs`, `src-tauri/tests/tray_model.rs` (new)

**Interfaces:**
- Produces:
  - Core:
    - constants `MILLIS_PER_SECOND: i64 = 1000`, `SECONDS_PER_MINUTE: i64 = 60`;
    - `DurationFormat::hms(ms: i64) -> String` → `H:MM:SS`, seconds floored, negatives → `0:00:00`;
    - `DurationFormat::minutes_of(ms: i64) -> i64`: whole minutes, half up (the rule `TimeEntry::minutes` has inline today; it now calls this).
  - Constants (`// Tray`):
    - item ids: `TRAY_ID = "main"`, `TRAY_ITEM_START = "tray-start"`, `TRAY_ITEM_STOP = "tray-stop"`, `TRAY_ITEM_OPEN = "tray-open"`, `TRAY_ITEM_QUIT = "tray-quit"`, `TRAY_ITEM_DESCRIPTION = "tray-description"`, `TRAY_ITEM_DETAIL = "tray-detail"`;
    - texts: `TRAY_TEXT_START = "▶  Start timer"`, `TRAY_TEXT_STOP = "■  Stop timer"`, `TRAY_TEXT_OPEN = "Open Tallyhour"`, `TRAY_TEXT_QUIT = "Quit"`;
    - `TRAY_DOT = "● "`, `TRAY_TOOLTIP = "Tallyhour"`.
    - The separator is the existing `SUBTITLE_SEPARATOR` (` · `).
  - `types/tray_model.rs` (all `Debug, Clone, PartialEq, Eq`):
    ```rust
    pub enum TrayMenu { Idle, Tracking { description: String, detail: String } }
    pub struct TrayModel { pub title: Option<String>, pub tooltip: String, pub menu: TrayMenu }
    pub enum TrayChange { Menu(TrayMenu), Header { description: String, detail: String }, Title(Option<String>), Tooltip(String) }
    ```
  - `TrayModelMapper::model(running: Option<&EntryView>, now_ms: i64, show_title: bool) -> TrayModel`.
  - `TrayDiff::changes(previous: Option<&TrayModel>, next: &TrayModel) -> Vec<TrayChange>`:
    - `Menu(next.menu)` when there is no previous model or the menu variant differs;
    - otherwise `Header{..}` when the tracking texts differ;
    - then `Title` if it differs, then `Tooltip` if it differs;
    - an empty list when the models are equal.
  - Test support: `running_view(id: i64, description: &str, project_name: &str, start_utc_ms: i64) -> EntryView` (a running `EntryView`: `end_utc_ms: None`, `to: None`, `minutes: None`).

- [ ] **Step 1: Write the failing tests.**

```rust
// crates/tallyhour-core/tests/duration.rs
#[test]
fn formats_a_running_clock_and_rounds_minutes_half_up() {
    assert_eq!(DurationFormat::hms(5_045_000), "1:24:05");
    assert_eq!(DurationFormat::hms(36_000_999), "10:00:00");
    assert_eq!(DurationFormat::hms(999), "0:00:00");
    assert_eq!(DurationFormat::hms(-5), "0:00:00");
    assert_eq!(DurationFormat::minutes_of(29_999), 0);
    assert_eq!(DurationFormat::minutes_of(30_000), 1);
}

// src-tauri/tests/tray_model.rs
const START: i64 = 1_765_600_000_000;
const NOW: i64 = START + 5_045_000; // 1:24:05 later

fn spec() -> EntryView { running_view(7, "Export spec for salary report", "Platform API", START) }

#[test]
fn tracking_shows_title_tooltip_and_header() {
    let model = TrayModelMapper::model(Some(&spec()), NOW, true);
    assert_eq!(model.title.as_deref(), Some("● 1:24:05"));
    assert_eq!(model.tooltip, "Tallyhour · 1:24:05");
    assert_eq!(model.menu, TrayMenu::Tracking {
        description: "Export spec for salary report".into(),
        detail: "● Platform API · 1:24:05".into(),
    });
}
#[test]
fn top_bar_switch_off_hides_only_the_title() {
    let model = TrayModelMapper::model(Some(&spec()), NOW, false);
    assert_eq!(model.title, None);
    assert_eq!(model.tooltip, "Tallyhour · 1:24:05");
}
#[test]
fn blank_description_idle_state_and_clock_skew() {
    let blank = running_view(7, "", "No project", START);
    assert!(matches!(TrayModelMapper::model(Some(&blank), NOW, true).menu,
        TrayMenu::Tracking { ref description, .. } if description == "(no description)"));
    assert_eq!(TrayModelMapper::model(None, NOW, true),
        TrayModel { title: None, tooltip: "Tallyhour".into(), menu: TrayMenu::Idle });
    assert_eq!(TrayModelMapper::model(Some(&spec()), START - 1_000, true).title.as_deref(), Some("● 0:00:00"));
}
#[test]
fn diff_rebuilds_the_menu_only_when_its_shape_changes() {
    let first = TrayModelMapper::model(Some(&spec()), NOW, true);
    let next = TrayModelMapper::model(Some(&spec()), NOW + 1_000, true);
    let idle = TrayModelMapper::model(None, NOW, true);
    assert_eq!(TrayDiff::changes(None, &first), vec![
        TrayChange::Menu(first.menu.clone()), TrayChange::Title(first.title.clone()), TrayChange::Tooltip(first.tooltip.clone())]);
    assert_eq!(TrayDiff::changes(Some(&first), &next), vec![
        TrayChange::Header { description: "Export spec for salary report".into(), detail: "● Platform API · 1:24:06".into() },
        TrayChange::Title(Some("● 1:24:06".into())), TrayChange::Tooltip("Tallyhour · 1:24:06".into())]);
    assert_eq!(TrayDiff::changes(Some(&next), &next), vec![]);
    assert_eq!(TrayDiff::changes(Some(&next), &idle), vec![
        TrayChange::Menu(TrayMenu::Idle), TrayChange::Title(None), TrayChange::Tooltip("Tallyhour".into())]);
    assert_eq!(TrayDiff::changes(Some(&idle), &idle), vec![]);
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour-core --test duration -- --test-threads=1`, then `cargo test -p tallyhour --test tray_model -- --test-threads=1`. Expected: FAIL (missing functions and modules).
- [ ] **Step 3: Implement** the core functions and constants, the `TimeEntry::minutes` reuse, the app constants, the types, both views and `running_view`.
- [ ] **Step 4: Run both again, one at a time, plus `cargo test -p tallyhour-core --test report_rows -- --test-threads=1`** (it covers `TimeEntry::minutes`). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): tray model and change diff"`

---

### Task 2: Tray Start continues the last entry

**Files:**
- Modify: `crates/tallyhour-store/src/repos/entries.rs`, `src-tauri/src/services/timer_service.rs`, `src-tauri/src/types/entry_fields.rs`
- Test: `crates/tallyhour-store/tests/entries.rs`, `src-tauri/tests/timer_service.rs`

**Interfaces:**
- Produces:
  - `EntryRepo::latest_finished(&self) -> Result<Option<TimeEntry>, StoreError>`: the finished entry with the greatest `start_utc` (ties: the greatest id); the running entry is ignored.
  - `EntryFields::blank() -> EntryFields`: `""`, no project, no tags, `billable: true` (the UI's `EMPTY_DRAFT`).
  - `TimerService::start_last(&self, now_ms: i64) -> Result<EntryView, AppError>` (spec 12, "continues the last entry's description and project"):
    - when a timer already runs, returns it unchanged;
    - else `continue_entry(latest.id, now_ms)` when there is a finished entry (description, project, tags and billable, as the tracker's continue does);
    - else `start(&EntryFields::blank(), now_ms)`.

- [ ] **Step 1: Write the failing tests.**

```rust
// crates/tallyhour-store/tests/entries.rs
#[test]
fn latest_finished_ignores_the_running_entry() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    assert!(repo.latest_finished().unwrap().is_none());
    repo.create(&finished("old", 1_000, 2_000)).unwrap();
    let newer = repo.create(&finished("newer", 5_000, 6_000)).unwrap();
    repo.start_timer(&draft("running"), 9_000).unwrap();
    assert_eq!(repo.latest_finished().unwrap().unwrap().id, newer.id);
}

// src-tauri/tests/timer_service.rs
#[test]
fn start_last_continues_the_latest_entry_or_starts_blank() {
    let db = migrated();
    let service = TimerService::new(&db, &FixedOffsetZone::new(0));
    let blank = service.start_last(utc(2026, 12, 9, 9, 0)).unwrap();
    assert_eq!((blank.description.as_str(), blank.project_id, blank.billable), ("", None, true));
    service.stop(utc(2026, 12, 9, 10, 0)).unwrap();
    // a finished "Sprint" entry with project 1, tag 2, billable false, from 10:00 to 11:00
    let next = service.start_last(utc(2026, 12, 9, 12, 0)).unwrap();
    assert_eq!((next.description.as_str(), next.project_id, next.tag_ids.clone(), next.billable),
               ("Sprint", Some(1), vec![2], false));
    assert_eq!(next.start_utc_ms, utc(2026, 12, 9, 12, 0));
    let again = service.start_last(utc(2026, 12, 9, 12, 5)).unwrap();
    assert_eq!(again.id, next.id); // already running: unchanged, no new row
}
```

(Create the "Sprint" entry with the project, tag and entry helpers this file already uses.)
- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour-store --test entries -- --test-threads=1`, then `cargo test -p tallyhour --test timer_service -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the repository query, `EntryFields::blank` and `start_last`.
- [ ] **Step 4: Run both again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): start the last entry again for the tray"`

---

### Task 3: Idle watch (away detection, including sleep)

**Files:**
- Create: `src-tauri/src/types/idle_period.rs`, `src-tauri/src/services/idle_watch.rs`
- Modify: `src-tauri/src/types/mod.rs`, `src-tauri/src/services/mod.rs`
- Test: `src-tauri/tests/idle_watch.rs` (new)

**Interfaces:**
- Produces:
  - `pub struct IdlePeriod { pub entry_id: i64, pub since_ms: i64, pub back_ms: i64 }` (`Debug, Clone, Copy, PartialEq, Eq`).
  - `IdleWatch::default()`:
    - `observe(&mut self, now_ms: i64, idle_ms: Option<u64>, running: Option<&EntryView>, threshold_minutes: Option<u32>) -> Option<IdlePeriod>`. `threshold_minutes` is `None` when the idle switch is off.
    - `pause(&mut self, now_ms: i64)`: forgets the away state but records the tick (used while a prompt is open, so the pause itself is not taken for a sleep gap).
  - Rules for `observe`, in order:
    1. It always records `now_ms` as the last tick at the end.
    2. With no running entry or no threshold, it clears the away state and returns `None`.
    3. If the away state belongs to another entry id, it clears it.
    4. It computes the candidate `since` values: `now − idle_ms` when `idle_ms ≥ threshold`, and the last tick when `now − last_tick ≥ threshold` (sleep). The away state keeps the earliest `since`, clamped to `max(since, entry.start_utc_ms)`.
    5. When away and back (`idle_ms` is `None` or `< threshold`), it sets `back = now − idle_ms.unwrap_or(0)`, clears the away state, and returns `Some(IdlePeriod)` only if `back − since ≥ threshold`.

- [ ] **Step 1: Write the failing tests** (threshold 10 min; `T = utc(2026, 12, 9, 10, 0)`; entry 7 started at `T − 1 h`).

```rust
#[test]
fn an_active_user_is_never_asked() { /* ticks T..T+5s with idle 0..1_000 -> all None */ }
#[test]
fn away_then_back_gives_one_period() {
    let mut watch = IdleWatch::default();
    assert_eq!(watch.observe(T, Some(600_000), Some(&entry7), Some(10)), None);
    assert_eq!(watch.observe(T + 1_000, Some(601_000), Some(&entry7), Some(10)), None);
    assert_eq!(watch.observe(T + 120_000, Some(2_000), Some(&entry7), Some(10)),
        Some(IdlePeriod { entry_id: 7, since_ms: T - 600_000, back_ms: T + 118_000 }));
    assert_eq!(watch.observe(T + 121_000, Some(3_000), Some(&entry7), Some(10)), None);
}
#[test]
fn a_sleep_gap_counts_even_without_an_idle_source() {
    let mut watch = IdleWatch::default();
    watch.observe(T, None, Some(&entry7), Some(10));
    assert_eq!(watch.observe(T + 8 * 3_600_000, None, Some(&entry7), Some(10)),
        Some(IdlePeriod { entry_id: 7, since_ms: T, back_ms: T + 8 * 3_600_000 }));
    let mut other = IdleWatch::default();
    other.observe(T, Some(0), Some(&entry7), Some(10));
    assert_eq!(other.observe(T + 5_000, Some(0), Some(&entry7), Some(10)), None); // a hiccup, not a sleep
}
#[test]
fn switched_off_no_timer_or_another_entry_never_asks() {
    // threshold None: idle 2h then back -> None; running None -> None;
    // away on entry 7, back with entry 8 running -> None
}
#[test]
fn away_time_before_the_entry_started_does_not_count() {
    let late = running_view(9, "x", "No project", T - 300_000);
    let mut watch = IdleWatch::default();
    watch.observe(T, Some(1_200_000), Some(&late), Some(10));
    assert_eq!(watch.observe(T + 60_000, Some(1_000), Some(&late), Some(10)), None); // 359 s < 10 min
}
#[test]
fn pause_forgets_the_away_state_without_a_gap() {
    let mut watch = IdleWatch::default();
    watch.observe(T, Some(700_000), Some(&entry7), Some(10));
    watch.pause(T + 1_000);
    assert_eq!(watch.observe(T + 2_000, Some(0), Some(&entry7), Some(10)), None);
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test idle_watch -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** `IdlePeriod` and `IdleWatch`. Use private fields `away: Option<(i64 /*entry id*/, i64 /*since*/)>` and `last_tick_ms: Option<i64>`, and private methods for the candidates and the return check. A tick gap that goes backwards (the clock was set back) is ignored.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): idle watch with sleep detection"`

---

### Task 4: Idle prompt view, inbox, resolution and commands

**Files:**
- Create:
  - `src-tauri/src/types/{idle_prompt_view,idle_choice}.rs`
  - `src-tauri/src/views/idle_prompt_mapper.rs`
  - `src-tauri/src/services/{idle_inbox,idle_service}.rs`
  - `src-tauri/src/commands/idle.rs`
- Modify:
  - `src-tauri/src/constants/mod.rs` (`IDLE_PROMPT_STALE`, `AWAY_MINUTES_UNIT = " min"`, `AWAY_HOURS_UNIT = " h"`)
  - `src-tauri/src/app/command_registry.rs`
  - `src-tauri/src/app/app_builder.rs` (`.manage(Arc::new(IdleInbox::default()))`)
  - `src-tauri/tests/support/mod.rs` (`Ipc::open` manages `Arc<IdleInbox>` too)
  - the `mod.rs` files
- Test: `src-tauri/tests/idle_service.rs` (new), `src-tauri/tests/ipc.rs`

**Interfaces:**
- Produces:
  - `IdleChoice` (`#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)] #[ts(export)] #[serde(rename_all = "lowercase")]`): `Keep | Trim | Stop`.
  - `IdlePromptView` (`Debug, Clone, PartialEq, Serialize, Deserialize, TS`, exported): `{ entry_id: i64, away_minutes: i64, away_label: String, since_label: String, project_name: String }`.
  - `IdlePromptMapper::view(period: &IdlePeriod, running: &EntryView, zone: &dyn LocalZone) -> IdlePromptView`:
    - `away_minutes = DurationFormat::minutes_of(back − since)`;
    - the labels follow the copy rules in Global Constraints;
    - `project_name = running.project_name`.
  - `IdleInbox` (`Default`; `Mutex<Option<(IdlePeriod, IdlePromptView)>>` inside; a poisoned lock is treated as empty):
    - `put(&self, period: IdlePeriod, prompt: IdlePromptView) -> bool`: false, and nothing changes, if a prompt is already open;
    - `pending(&self) -> Option<IdlePromptView>`;
    - `is_open(&self) -> bool`;
    - `take(&self) -> Option<IdlePeriod>`: clears the inbox.
  - `IdleService::new(db, zone).resolve(&self, period: Option<IdlePeriod>, choice: IdleChoice, now_ms: i64) -> Result<Option<EntryView>, AppError>`:
    - `AppError::InvalidInput(IDLE_PROMPT_STALE)` when the period is `None`, nothing runs, or the running id ≠ `period.entry_id`. Nothing is written.
    - With `since = max(period.since_ms, running.start_utc_ms)`:
      - `Keep` → the running view;
      - `Trim` → the running entry's start becomes `min(running.start + (back − since), now_ms)`. It is written through `EntryRepo::update` with `EntryFields::of_entry(&running).draft(new_start, None)`, and the result stays open;
      - `Stop` → `since ≤ running.start` discards the entry (`Ok(None)`); otherwise it stops at `since` and returns the stopped view.
  - Commands, in `commands/idle.rs`:
    - `pending_idle(inbox: State<'_, Arc<IdleInbox>>) -> Option<IdlePromptView>`;
    - `resolve_idle(state, inbox, choice: IdleChoice) -> Result<Option<EntryView>, AppError>`: takes the period from the inbox first, so a stale prompt is cleared even when refused, then runs `IdleService` with `Now::system()`.

- [ ] **Step 1: Write the failing tests** (`idle_service.rs`; zone `FixedOffsetZone::new(0)` unless noted; running entry 1 `"Sprint"` on `Platform API`, started at 09:00 on Dec 9).

```rust
fn period(since: (u32, u32), back: (u32, u32)) -> IdlePeriod { /* Dec 9 times, entry_id = running id */ }

#[test]
fn keep_changes_nothing() { /* resolve(Some(p 10:00→10:20), Keep, 10:21) -> Some(view) with start 09:00; running() unchanged */ }
#[test]
fn trim_moves_the_start_forward_by_the_time_away() {
    let kept = service.resolve(Some(period((10, 0), (10, 20))), IdleChoice::Trim, utc(2026, 12, 9, 10, 21)).unwrap().unwrap();
    assert_eq!(kept.start_utc_ms, utc(2026, 12, 9, 9, 20));
    assert_eq!(kept.end_utc_ms, None);
}
#[test]
fn trim_counts_only_time_after_the_start() {
    // since 08:50 (before the 09:00 start), back 09:30 -> start becomes 09:30
}
#[test]
fn stop_ends_the_entry_when_the_idle_time_began() {
    let stopped = service.resolve(Some(period((10, 0), (10, 20))), IdleChoice::Stop, utc(2026, 12, 9, 10, 21)).unwrap().unwrap();
    assert_eq!((stopped.end_utc_ms, stopped.minutes), (Some(utc(2026, 12, 9, 10, 0)), Some(60)));
    assert!(TimerService::new(&db, &zone).running().unwrap().is_none());
}
#[test]
fn stop_discards_an_entry_that_was_idle_throughout() {
    assert_eq!(service.resolve(Some(period((8, 30), (9, 40))), IdleChoice::Stop, utc(2026, 12, 9, 9, 41)).unwrap(), None);
    // no running entry and no entry row left
}
#[test]
fn a_stale_period_is_refused_and_writes_nothing() {
    for p in [None, Some(IdlePeriod { entry_id: 999, ..period((10, 0), (10, 20)) })] {
        let error = service.resolve(p, IdleChoice::Trim, utc(2026, 12, 9, 10, 21)).unwrap_err();
        assert_eq!(error.to_string(), "The timer changed since you were away, so nothing was removed");
    }
    // running start still 09:00; after stop_timer, a valid-looking period is refused too
}
#[test]
fn prompt_labels() {
    let view = IdlePromptMapper::view(&period((10, 0), (10, 12)), &running, &FixedOffsetZone::new(210));
    assert_eq!((view.away_minutes, view.away_label.as_str(), view.since_label.as_str(), view.project_name.as_str()),
               (12, "12 min", "13:30", "Platform API"));
    // since Dec 8 18:05, back Dec 9 08:40, zone 0 -> "14 h 35 min", "Tue, Dec 8 18:05"; 120 min -> "2 h"
}
#[test]
fn the_inbox_holds_one_prompt() {
    let inbox = IdleInbox::default();
    assert!(inbox.put(p1, view1.clone()));
    assert!(!inbox.put(p2, view2));
    assert_eq!(inbox.pending(), Some(view1));
    assert_eq!(inbox.take(), Some(p1));
    assert!(!inbox.is_open());
}

// ipc.rs
#[test]
fn idle_commands_without_a_prompt() {
    let ipc = Ipc::open(&paths);
    let pending: Option<IdlePromptView> = ipc.call("pending_idle", json!({}));
    assert!(pending.is_none());
    let refused = ipc.call_error("resolve_idle", json!({ "choice": "keep" }));
    assert_eq!((refused.code.as_str(), refused.message.as_str()),
               ("invalid_input", "The timer changed since you were away, so nothing was removed"));
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test idle_service -- --test-threads=1`, then `--test ipc`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, mapper, inbox, service, commands and registry entries, and manage the inbox in `AppBuilder` and in `Ipc::open`.
- [ ] **Step 4: Run both again, one at a time.** Expected: PASS.
- [ ] **Step 5: Regenerate and lint.** `pnpm types`, then `pnpm lint:rust`. Expected: new `ui/src/types/generated/IdleChoice.ts` and `IdlePromptView.ts`, with no `bigint`. Clippy and fmt clean.
- [ ] **Step 6: Commit.** `git commit -m "feat(app): idle prompt, inbox and resolve_idle"`

---

### Task 5: Start reminder, long-timer warning and their notices

**Files:**
- Create: `src-tauri/src/types/notice.rs`, `src-tauri/src/services/{start_reminder,long_timer_watch}.rs`, `src-tauri/src/views/notice_factory.rs`
- Modify: `src-tauri/src/constants/mod.rs`, the `mod.rs` files
- Test: `src-tauri/tests/reminders.rs` (new)

**Interfaces:**
- Produces:
  - `pub struct Notice { pub title: String, pub body: String }` (`Debug, Clone, PartialEq, Eq`).
  - Constants (`// Reminders`):
    - `REMINDER_WINDOW_MINUTES: i64 = 120`;
    - start notice: `NOTICE_START_TITLE = "Time to start tracking"`, `NOTICE_START_BODY_PREFIX = "It's past "`, `NOTICE_START_BODY_SUFFIX = " and no timer is running."`;
    - long-timer notice: `NOTICE_LONG_TITLE = "Timer still running"`, `NOTICE_LONG_BODY_PREFIX = "The timer on "`, `NOTICE_LONG_BODY_MIDDLE = " has run for "`, `NOTICE_LONG_BODY_SUFFIX = ". Stop it if you forgot."`.
  - `StartReminder::default().due(&mut self, local_now: NaiveDateTime, tracking: &TrackingSettings, running: bool) -> bool`, under rule D7:
    - Monday to Friday, the switch on, the date not yet handled, and `reminder_time ≤ time < reminder_time + 120 min` (no wrap past midnight);
    - then the date is marked handled whether or not a timer runs;
    - it returns true only when nothing runs.
  - `LongTimerWatch::default().due(&mut self, now_ms: i64, running: Option<&EntryView>, tracking: &TrackingSettings) -> Option<i64>`:
    - the elapsed minutes, once per entry id, when the switch is on and `now − start ≥ hours × 3_600_000`;
    - the warned id is kept in memory only (D3).
  - `NoticeFactory::start(reminder_time: NaiveTime) -> Notice`; `NoticeFactory::long_timer(running: &EntryView, minutes: i64) -> Notice` (`DurationFormat::hm`).

- [ ] **Step 1: Write the failing tests** (Mon = Dec 14 2026, Sat = Dec 12; defaults: reminder 09:30, long timer 10 h, both on).

```rust
fn at(day: u32, h: u32, m: u32) -> NaiveDateTime { d(2026, 12, day).and_hms_opt(h, m, 0).unwrap() }

#[test]
fn reminds_once_on_a_weekday_at_the_time() {
    let mut r = StartReminder::default(); let s = TrackingSettings::default();
    assert!(!r.due(at(14, 9, 29), &s, false));
    assert!(r.due(at(14, 9, 30), &s, false));
    assert!(!r.due(at(14, 9, 31), &s, false));
    assert!(r.due(at(15, 9, 30), &s, false));
}
#[test]
fn never_on_weekends_or_when_switched_off() { /* Sat 12 and Sun 13 at 09:30 -> false; start_reminder false on Mon -> false */ }
#[test]
fn a_late_wake_reminds_inside_the_window_only() {
    // fresh reminders: Mon 09:45 -> true; Mon 11:29 -> true; Mon 11:31 -> false
}
#[test]
fn a_running_timer_at_the_time_handles_the_day() {
    let mut r = StartReminder::default(); let s = TrackingSettings::default();
    assert!(!r.due(at(14, 9, 30), &s, true));
    assert!(!r.due(at(14, 9, 40), &s, false));
}
#[test]
fn changing_the_time_after_it_fired_does_not_fire_again_that_day() { /* fired 09:30; settings 10:00; 10:00 -> false */ }
#[test]
fn long_timer_warns_once_per_entry_and_on_start_up() {
    let mut w = LongTimerWatch::default(); let s = TrackingSettings::default();
    let e = running_view(1, "x", "Platform API", T0);
    assert_eq!(w.due(T0 + 599 * 60_000, Some(&e), &s), None);
    assert_eq!(w.due(T0 + 600 * 60_000, Some(&e), &s), Some(600));
    assert_eq!(w.due(T0 + 601 * 60_000, Some(&e), &s), None);
    let next = running_view(2, "y", "Platform API", T0);
    assert_eq!(w.due(T0 + 700 * 60_000, Some(&next), &s), Some(700));
    assert_eq!(LongTimerWatch::default().due(T0 + 720 * 60_000, Some(&e), &s), Some(720)); // a fresh watch = after restart
    // long_timer_warning false -> None; running None -> None
}
#[test]
fn notice_copy() {
    assert_eq!(NoticeFactory::start(NaiveTime::from_hms_opt(9, 30, 0).unwrap()),
        Notice { title: "Time to start tracking".into(), body: "It's past 09:30 and no timer is running.".into() });
    assert_eq!(NoticeFactory::long_timer(&running_view(1, "x", "Platform API", T0), 600).body,
        "The timer on Platform API has run for 10:00. Stop it if you forgot.");
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test reminders -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the type, the two watches and the factory.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): start reminder and long-timer warning"`

---

### Task 6: Tracking loop, ports and the runner step (with fakes)

**Files:**
- Create:
  - `src-tauri/src/types/{tracking_snapshot,tick,runner_parts}.rs`
  - `src-tauri/src/services/{tracking_loop,tracking_snapshot_service}.rs`
  - `src-tauri/src/ports/{mod,idle_source,notifier,tray_view,ui_signal,snapshot_source}.rs`
  - `src-tauri/src/app/tracking_runner.rs`
  - `src-tauri/tests/support/fakes.rs`
- Modify: `src-tauri/src/lib.rs` (`pub mod ports;`), `src-tauri/src/app/mod.rs`, the `mod.rs` files, `src-tauri/tests/support/mod.rs` (`pub mod fakes;`)
- Test: `src-tauri/tests/tracking_runner.rs` (new)

**Interfaces:**
- Consumes: Tasks 1, 3, 4, 5.
- Produces:
  - Ports:
    - `trait IdleSource { fn idle_ms(&mut self) -> Option<u64>; }`
    - `trait Notifier { fn notify(&self, notice: &Notice); }`
    - `trait TrayView { fn apply(&self, change: &TrayChange); }`
    - `trait UiSignal { fn idle_prompt(&self, prompt: &IdlePromptView); fn timer_changed(&self); }`
    - `trait SnapshotSource { fn snapshot(&self) -> Result<TrackingSnapshot, AppError>; }`
  - Types:
    - `TrackingSnapshot { pub running: Option<EntryView>, pub tracking: TrackingSettings }`
    - `TickInput { pub now_ms: i64, pub local_now: NaiveDateTime, pub snapshot: TrackingSnapshot, pub idle_ms: Option<u64>, pub prompt_open: bool }`
    - `TickOutput { pub tray: Vec<TrayChange>, pub notices: Vec<Notice>, pub idle: Option<IdlePeriod> }`
    - `RunnerParts { pub snapshots: Box<dyn SnapshotSource + Send>, pub idle: Box<dyn IdleSource + Send>, pub notifier: Box<dyn Notifier + Send>, pub tray: Box<dyn TrayView + Send>, pub ui: Box<dyn UiSignal + Send>, pub inbox: Arc<IdleInbox>, pub zone: Box<dyn LocalZone + Send> }`
  - `TrackingSnapshotService::new(db: &Database, zone: &dyn LocalZone).snapshot() -> Result<TrackingSnapshot, AppError>`: `TimerService::running()` and `SettingsRepo::load()?.tracking`.
  - `TrackingLoop::default().tick(&mut self, input: &TickInput) -> TickOutput`:
    - tray: `TrayModelMapper::model(running, now, show_in_top_bar)`, diffed against the previous model (kept in the loop);
    - idle: `prompt_open` → `IdleWatch::pause(now)`; else `observe(now, idle_ms, running, idle_prompt.then_some(idle_minutes))`;
    - notices, start first: `StartReminder::due(local_now, …, running.is_some())` → `NoticeFactory::start(reminder_time)`; `LongTimerWatch::due` → `NoticeFactory::long_timer`.
  - `TrackingRunner::new(parts: RunnerParts)`:
    - `step(&mut self, now_ms: i64)`:
      1. Read the snapshot. On error, log with `eprintln!` and return, with nothing applied.
      2. Read `idle_ms` from the idle source.
      3. Build `local_now = zone.local(now_ms)` and `prompt_open = inbox.is_open()`, then run the tick.
      4. Apply each tray change in order and send each notice.
      5. For an idle period, build the prompt with `IdlePromptMapper::view` (with the snapshot's running entry) and, if `inbox.put` accepts it, call `ui.idle_prompt`.
    - `spawn(self) -> JoinHandle<()>`: a named thread `tallyhour-tracking` that loops `step(Clock::now_ms())` and sleeps `TICK_MS`.
  - Fakes (`tests/support/fakes.rs`): `FakeSnapshots`, `FakeIdle`, `FakeNotifier`, `FakeTray`, `FakeUi`. Each shares its state through an `Arc<Mutex<…>>` handle that the test keeps:
    - `FakeSnapshots` serves a settable `Result`;
    - `FakeIdle` serves a settable `Option<u64>`;
    - the other three record their calls.

- [ ] **Step 1: Write the failing tests** (zone `FixedOffsetZone::new(0)`; `MON_0930 = utc(2026, 12, 14, 9, 30)`).

```rust
#[test]
fn first_step_draws_the_tracking_tray() {
    // snapshot: running "Export spec for salary report" on Platform API, started MON_0930 - 5_045_000
    runner.step(MON_0930);
    assert_eq!(tray.changes()[1], TrayChange::Title(Some("● 1:24:05".into())));
    assert!(matches!(tray.changes()[0], TrayChange::Menu(TrayMenu::Tracking { .. })));
    runner.step(MON_0930); assert_eq!(tray.changes().len(), 3); // nothing new for an equal model
}
#[test]
fn coming_back_asks_once_and_does_not_stack() {
    idle.set(Some(600_000)); runner.step(T);
    idle.set(Some(2_000)); runner.step(T + 120_000);
    assert_eq!(ui.prompts().len(), 1);
    assert_eq!(ui.prompts()[0].away_label, "12 min");            // 718 s, half up
    assert!(inbox.pending().is_some());
    idle.set(Some(900_000)); runner.step(T + 1_020_000);
    idle.set(Some(1_000)); runner.step(T + 1_100_000);
    assert_eq!(ui.prompts().len(), 1);                            // still the first prompt
}
#[test]
fn the_start_reminder_is_sent_once() {
    // snapshot: nothing running, default settings; step(MON_0930) then step(MON_0930 + 1_000)
    assert_eq!(notifier.sent(), vec![NoticeFactory::start(NaiveTime::from_hms_opt(9, 30, 0).unwrap())]);
}
#[test]
fn an_old_running_entry_warns_on_the_first_step() { /* started 12 h before; first step -> one "Timer still running" notice */ }
#[test]
fn a_failed_snapshot_changes_nothing() { /* FakeSnapshots Err(AppError::Database(..)) -> step: no tray change, no notice, no prompt */ }
#[test]
fn the_snapshot_reads_the_running_entry_and_settings() {
    // migrated db; save settings with show_in_top_bar false; start a timer
    let snapshot = TrackingSnapshotService::new(&db, &FixedOffsetZone::new(0)).snapshot().unwrap();
    assert!(snapshot.running.is_some());
    assert!(!snapshot.tracking.show_in_top_bar);
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test tracking_runner -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the ports, types, loop, snapshot service, runner and fakes.
- [ ] **Step 4: Run it again, then `idle_watch` and `reminders`, one at a time.** Expected: PASS. Then `pnpm lint:rust`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): tracking loop and runner behind ports"`

---

### Task 7: Dependencies and the idle, notification and snapshot adapters

**Files:**
- Modify:
  - `Cargo.toml` (workspace): `tauri = { version = "=2.13.1", features = ["tray-icon"] }`, plus `tauri-plugin-notification`, `zbus` and `objc2-core-graphics` as in Tech Stack;
  - `src-tauri/Cargo.toml`: `tauri-plugin-notification = { workspace = true }`; `[target.'cfg(target_os = "linux")'.dependencies] zbus = { workspace = true }`; `[target.'cfg(target_os = "macos")'.dependencies] objc2-core-graphics = { workspace = true }`;
  - `Cargo.lock`, `src-tauri/src/lib.rs` (`pub mod platform;`), `src-tauri/src/constants/mod.rs`.
- Create: `src-tauri/src/platform/{mod,system_idle,mutter_idle,mac_idle,no_idle,tauri_notifier,state_snapshots}.rs`
- Test: `src-tauri/tests/platform_idle.rs` (new; one `#[ignore]`d live test)

**Interfaces:**
- Consumes: the Task 6 ports.
- Produces:
  - Constants: `MUTTER_IDLE_BUS = "org.gnome.Mutter.IdleMonitor"`, `MUTTER_IDLE_PATH = "/org/gnome/Mutter/IdleMonitor/Core"`, `MUTTER_IDLE_INTERFACE = "org.gnome.Mutter.IdleMonitor"`, `MUTTER_IDLE_METHOD = "GetIdletime"`, `TICK_MS: u64 = 1000`, `TRACKING_THREAD = "tallyhour-tracking"`.
  - `SystemIdle::source() -> Box<dyn IdleSource + Send>`: `MutterIdle` on Linux, `MacIdle` on macOS, `NoIdle` elsewhere (`#[cfg]` here only).
  - `MutterIdle` (Linux):
    - holds an `Option<zbus::blocking::Connection>`, opened lazily on the session bus;
    - `idle_ms` calls `GetIdletime` (returns `u64` ms) through `zbus::blocking::Proxy`;
    - on any error it drops the connection, logs once with `eprintln!` (a `warned` flag), and returns `None`.
  - `MacIdle` (macOS): `CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, CGEventType(u32::MAX))` (`kCGAnyInputEventType`) × 1000 as `u64`; a negative or non-finite value gives `None`.
  - `NoIdle`: always `None`.
  - `TauriNotifier { handle: AppHandle }`: `handle.notification().builder().title(..).body(..).show()`; a failure is logged.
  - `StateSnapshots { handle: AppHandle }`: `handle.state::<AppState>().with_db(|db| TrackingSnapshotService::new(db, &SystemZone).snapshot())`.

- [ ] **Step 1: Check memory and add the dependencies.** Run `free -m` (stop under 3 GB available). Edit both manifests, then `cargo update -p notify-rust --precise 4.18.2` if `Cargo.lock` resolved `notify-rust` 4.19 (that version pulls zbus 6). Verify with `cargo tree -p tallyhour -i zbus -e normal --target x86_64-unknown-linux-gnu`. Expected: a single `zbus v5.19.0`. Also `grep -A1 'name = "tauri-plugin-notification"' Cargo.lock`. Expected: `version = "2.8.1"`.
- [ ] **Step 2: Write the live test** (ignored in CI; this machine runs GNOME).

```rust
#[test]
#[ignore = "needs a GNOME session bus"]
fn mutter_reports_an_idle_time() {
    assert!(SystemIdle::source().idle_ms().is_some());
}
```

- [ ] **Step 3: Implement** the adapters and constants. Register nothing in `AppBuilder` yet (Task 8).
- [ ] **Step 4: Compile, lint and run the live test.** `cargo test -p tallyhour --test platform_idle -- --ignored --test-threads=1`. Expected: PASS on the owner's GNOME session; record the result in the ledger. Then `pnpm lint:rust`. Expected: clean. The macOS file is not compiled here; it goes to the owner checks.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): idle sources, notifier and snapshot adapters"`

---

### Task 8: Tray icon, window policy, quit, and starting the runner

**Files:**
- Create:
  - `src-tauri/src/platform/{tray_glyph,tray_menu_builder,tauri_tray,tauri_ui_signal}.rs`
  - `src-tauri/src/app/{window_policy,tray_actions}.rs`
  - `src-tauri/src/commands/app_control.rs`
- Modify: `src-tauri/src/app/app_builder.rs`, `src-tauri/src/app/command_registry.rs` (+ `quit_app`), `src-tauri/src/lib.rs`, `src-tauri/src/constants/mod.rs`, the `mod.rs` files
- Test: `src-tauri/tests/tray_glyph.rs` (new)

**Interfaces:**
- Consumes: Tasks 1, 2, 6, 7.
- Produces:
  - Constants: `TRAY_GLYPH_SIZE: u32 = 32`, `TRAY_GLYPH_RGB_LINUX: [u8; 3] = [0xF2, 0xF4, 0xF5]`, `TRAY_GLYPH_RGB_MACOS: [u8; 3] = [0, 0, 0]`, `EVENT_TIMER_CHANGED = "timer-changed"`, `EVENT_IDLE_PROMPT = "idle-prompt"`.
  - `TrayGlyph::rgba(size: u32, rgb: [u8; 3]) -> Vec<u8>`:
    - a ring with outer radius `size/2 − 1` and stroke `size/10.7` (1.5 px at 16 px, as in the mockup), plus a vertical hand from the center toward the top, `size/10.7` wide and `size × 5/16` long;
    - opaque `rgb` on the glyph, fully transparent elsewhere, with no anti-aliasing.
  - `TrayMenuBuilder::build(app: &AppHandle, menu: &TrayMenu) -> tauri::Result<(Menu<Wry>, Option<(MenuItem<Wry>, MenuItem<Wry>)>)>`: the menu of Global Constraints, using the Task 1 ids. The header items are disabled and returned so their text can change.
  - `TauriTray::create(app: &AppHandle) -> tauri::Result<TauriTray>`:
    - `TrayIconBuilder::with_id(TRAY_ID)`, icon `Image::new_owned(TrayGlyph::rgba(..), 32, 32)`;
    - `icon_as_template(true)` on macOS, `show_menu_on_left_click(true)`, tooltip `TRAY_TOOLTIP`, the Idle menu;
    - `on_menu_event` → `TrayActions::handle`.
  - `impl TrayView for TauriTray`: `Menu` → rebuild and `set_menu`, keeping the header items in a `Mutex`; `Header` → `set_text` on both; `Title` → `set_title`; `Tooltip` → `set_tooltip`. Errors are logged.
  - `TauriUiSignal { handle }`: `idle_prompt` → `WindowPolicy::show_main(handle)`, then `emit(EVENT_IDLE_PROMPT, prompt)`; `timer_changed` → `emit(EVENT_TIMER_CHANGED, ())`.
  - `TrayActions::handle(app: &AppHandle, id: &str)`:
    - `TRAY_ITEM_STOP` → `TimerService::stop(Clock::now_ms())`, then `timer_changed`;
    - `TRAY_ITEM_START` → `TimerService::start_last(Clock::now_ms())`, then `timer_changed`;
    - `TRAY_ITEM_OPEN` → `WindowPolicy::show_main`;
    - `TRAY_ITEM_QUIT` → `app.exit(0)`;
    - service errors are logged.
  - `WindowPolicy`:
    - `show_main(handle)`, moved from `AppBuilder::show_main_window`; the single-instance callback uses it;
    - `on_window_event(window, event)`: `CloseRequested` on `MAIN_WINDOW_LABEL` → `api.prevent_close()` and `window.hide()`;
    - `on_run_event(handle, event)`: `#[cfg(target_os = "macos")] RunEvent::Reopen { .. }` → `show_main`.
  - `quit_app(app: AppHandle)` → `app.exit(0)`.
  - `AppBuilder`:
    - adds `.plugin(tauri_plugin_notification::init())` and `.on_window_event(WindowPolicy::on_window_event)`;
    - in `setup`, after `app.manage(state)`: create `TauriTray`, build `RunnerParts` (`StateSnapshots`, `SystemIdle::source()`, `TauriNotifier`, the tray, `TauriUiSignal`, the managed `Arc<IdleInbox>`, `Box::new(SystemZone)`), then `TrackingRunner::new(parts).spawn()`;
    - a tray creation failure is logged, the runner then gets a no-op `TrayView` (a private `NoTray` in `tauri_tray.rs`), and the app still runs.
  - `lib.rs`: `AppBuilder::build(..).build(tauri::generate_context!()).expect(..).run(WindowPolicy::on_run_event)`.

- [ ] **Step 1: Write the failing test.**

```rust
#[test]
fn the_glyph_is_a_ring_with_a_hand_on_transparency() {
    let px = TrayGlyph::rgba(32, [0xF2, 0xF4, 0xF5]);
    assert_eq!(px.len(), 32 * 32 * 4);
    let alpha = |x: usize, y: usize| px[(y * 32 + x) * 4 + 3];
    assert_eq!(alpha(0, 0), 0);                     // corner
    assert_eq!(alpha(16, 1), 255);                  // top of the ring
    assert_eq!(alpha(16, 12), 255);                 // the hand, above the center
    assert_eq!(alpha(10, 22), 0);                   // inside the ring, away from the hand
    assert!(px.chunks(4).filter(|p| p[3] == 255).all(|p| p[..3] == [0xF2, 0xF4, 0xF5]));
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test tray_glyph -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the glyph, menu builder, tray, UI signal, tray actions, window policy, `quit_app`, the `AppBuilder` wiring and `lib.rs`.
- [ ] **Step 4: Run it again, then `ipc` (the registry still builds on the mock runtime), one at a time.** Expected: PASS. Then `pnpm lint:rust`. Expected: clean.
- [ ] **Step 5: Smoke the real app (memory permitting).**
  1. Run `free -m`.
  2. Run `TALLYHOUR_DATA_DIR=$(mktemp -d) timeout 120 pnpm tauri dev` in the background.
  3. Once the window is up, run `gdbus call --session --dest org.kde.StatusNotifierWatcher --object-path /StatusNotifierWatcher --method org.freedesktop.DBus.Properties.Get org.kde.StatusNotifierWatcher RegisteredStatusNotifierItems`. Expected: the list contains an item owned by the Tallyhour process. The output shows no panic.
  4. Stop the dev process.
  5. Record the result in the ledger. If memory is short, record "deferred to owner check 1".
- [ ] **Step 6: Commit.** `git commit -m "feat(app): tray icon and menu, close to tray, quit, tracking runner"`

---

### Task 9: UI bridge: idle service, backend events, quit and the preview sample

**Files:**
- Create:
  - `ui/src/constants/{events,idle}.ts`
  - `ui/src/services/{IdleService,BackendEvents,AppControlService,IdleSample,QuitShortcut}.ts`
  - `ui/src/stores/__tests__/support/{FakeIdleApi,FakeEventsApi}.ts`
- Modify: `ui/src/constants/commands.ts` (`pendingIdle: "pending_idle"`, `resolveIdle: "resolve_idle"`, `quitApp: "quit_app"`), `ui/src/types/api.ts`
- Test: `ui/src/services/__tests__/{IdleService,AppControlService,IdleSample,QuitShortcut}.test.ts` (new)

**Interfaces:**
- Produces:
  - `constants/events.ts`: `EVENTS = { timerChanged: "timer-changed", idlePrompt: "idle-prompt" } as const`; `type EventName` in `types/api.ts`.
  - `constants/idle.ts`:
    - `IDLE_PREVIEW_MINUTES = 12`;
    - `IDLE_TEXT = { dialogLabel: "You were away", title: (away: string) => \`You were away for ${away}\`, body: (since: string, project: string) => \`Your computer was idle since ${since} while the timer was running on ${project}. What should happen to that time?\`, keep: "Keep the time", trim: "Remove the idle time and keep going", stop: "Remove it and stop the timer", removed: (away: string) => \`Removed ${away} of idle time\`, preview: "Preview the idle prompt", previewProject: "your last project", previewAway: "12 min" }`.
  - `types/api.ts`:
    - `interface IdleApi { pending(): Promise<IdlePromptView | null>; resolve(choice: IdleChoice): Promise<EntryView | null> }`;
    - `interface EventsApi { listen<T>(name: EventName, handler: (payload: T) => void): Promise<() => void> }`;
    - `interface AppControlApi { quit(): Promise<void> }`.
  - `IdleService implements IdleApi`: `TauriBridge.invoke(COMMANDS.pendingIdle)` and `invoke(COMMANDS.resolveIdle, { choice })`.
  - `BackendEvents implements EventsApi`: wraps `listen` from `@tauri-apps/api/event` and passes `event.payload`.
  - `AppControlService implements AppControlApi`: `invoke(COMMANDS.quitApp)`.
  - `IdleSample.preview(nowMs: number, running: EntryView | null): IdlePromptView`:
    - `{ entry_id: running?.id ?? 0, away_minutes: 12, away_label: "12 min" }`;
    - `since_label: TimeText.clock(new Date(nowMs − 12 min))`;
    - `project_name: running?.project_name ?? "your last project"`.
  - `QuitShortcut.matches(event: Pick<KeyboardEvent, "key" | "ctrlKey" | "metaKey" | "altKey" | "shiftKey">): boolean`: Ctrl or Cmd plus `q`/`Q`, with no Alt and no Shift.
  - Fakes: `FakeIdleApi` (`pending = vi.fn().mockResolvedValue(null)`, `resolve = vi.fn()`, and a static `prompt(patch?)` builder with the Task 4 values: entry 1, 12, `"12 min"`, `"14:20"`, `"Platform API"`). `FakeEventsApi` keeps its handlers per name, has `emit(name, payload)`, and `listen` resolves to an unlisten `vi.fn()`.

- [ ] **Step 1: Write the failing tests.**

```ts
// IdleService.test.ts (IpcRecorder, as SettingsService.test.ts)
it("asks for the pending prompt and resolves a choice", async () => {
  const calls = IpcRecorder.start(null);
  await new IdleService().pending(); await new IdleService().resolve("trim");
  expect(calls).toEqual([["pending_idle", {}], ["resolve_idle", { choice: "trim" }]]);
});
// AppControlService.test.ts
it("quits through the backend", async () => { /* calls -> [["quit_app", {}]] */ });
// IdleSample.test.ts
it("builds the mockup's 12-minute sample on the running project", () => {
  const now = new Date(2026, 11, 9, 14, 32).getTime();
  expect(IdleSample.preview(now, FakeTrackerApi.view({ id: 3, project_name: "Platform API" }))).toEqual(
    { entry_id: 3, away_minutes: 12, away_label: "12 min", since_label: "14:20", project_name: "Platform API" });
  expect(IdleSample.preview(now, null).project_name).toBe("your last project");
});
// QuitShortcut.test.ts
it.each([
  [{ key: "q", ctrlKey: true }, true], [{ key: "Q", metaKey: true }, true],
  [{ key: "q", ctrlKey: true, shiftKey: true }, false], [{ key: "q" }, false], [{ key: "w", ctrlKey: true }, false],
])("%o -> %s", (event, expected) => {
  expect(QuitShortcut.matches({ ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...event })).toBe(expected);
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the constants, types, services and fakes.
- [ ] **Step 4: Run them again, one at a time, plus `TauriBridge.test.ts`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): idle, events and quit bridge"`

---

### Task 10: Idle store, timer sync and event wiring

**Files:**
- Create: `ui/src/stores/{IdleStore,TimerSync,EventWiring}.ts`, `ui/src/types/idle.ts`
- Test: `ui/src/stores/__tests__/{IdleStore,TimerSync,EventWiring}.test.ts` (new)

**Interfaces:**
- Consumes: Task 9; plan 6's `ViewReloader.reload(): void`; `Loadable` (`types/projects.ts`).
- Produces:
  - `types/idle.ts`: `type IdleState = { prompt: IdlePromptView; preview: boolean }`.
  - `IdleStore(api: IdleApi, toasts: ToastStore, onresolved: () => void)`:
    - `prompt: Readable<IdlePromptView | null>`;
    - `load(): Promise<void>` (shows a pending prompt; failures go to `ErrorReporter`);
    - `show(prompt: IdlePromptView): void`; `preview(prompt: IdlePromptView): void`;
    - `resolve(choice: IdleChoice): Promise<void>`:
      1. Clear the prompt first (one click closes the dialog).
      2. For a preview, stop there with no API call.
      3. Otherwise, inside `errors.run`: call `api.resolve`, then toast — `trim` → `IDLE_TEXT.removed(prompt.away_label)`; `stop` → `MESSAGES.saved(entry.duration_label, entry.project_name)`, or `MESSAGES.runningDiscarded` when `null`; `keep` → nothing.
      4. Then always `onresolved()`, even after a refusal, because the timer changed.
  - `TimerSync(tracker: Loadable, views: { reload(): void })`: `refresh(): Promise<void>` = `await tracker.load()`, then `views.reload()`.
  - `EventWiring(events: EventsApi, timer: TimerSync, idle: IdleStore)`: `start(): Promise<() => void>` listens to `EVENTS.timerChanged` → `timer.refresh()` and to `EVENTS.idlePrompt` → `idle.show(payload)`, and resolves to one function that calls both unlisteners.

- [ ] **Step 1: Write the failing tests.**

```ts
// IdleStore.test.ts
it("loads a pending prompt", async () => {
  api.pending.mockResolvedValue(FakeIdleApi.prompt()); await store.load();
  expect(get(store.prompt)?.away_label).toBe("12 min");
});
it.each([
  ["keep", FakeTrackerApi.view(), null],
  ["trim", FakeTrackerApi.view(), "Removed 12 min of idle time"],
  ["stop", FakeTrackerApi.view({ duration_label: "1:00", project_name: "Platform API" }), "Saved 1:00 on Platform API"],
  ["stop", null, "Running entry discarded"],
] as const)("%s resolves, toasts and reloads", async (choice, answer, toast) => {
  store.show(FakeIdleApi.prompt()); api.resolve.mockResolvedValue(answer);
  await store.resolve(choice);
  expect(api.resolve).toHaveBeenCalledWith(choice); expect(get(store.prompt)).toBeNull();
  expect(get(toasts.current)?.message ?? null).toBe(toast); expect(onresolved).toHaveBeenCalledTimes(1);
});
it("a stale answer toasts the refusal and still reloads", async () => {
  store.show(FakeIdleApi.prompt());
  api.resolve.mockRejectedValue({ code: "invalid_input", message: "The timer changed since you were away, so nothing was removed" });
  await store.resolve("trim");
  expect(get(toasts.current)?.message).toBe("The timer changed since you were away, so nothing was removed");
  expect(onresolved).toHaveBeenCalledTimes(1);
});
it("a preview closes without calling the backend", async () => {
  store.preview(FakeIdleApi.prompt()); await store.resolve("stop");
  expect(api.resolve).not.toHaveBeenCalled(); expect(onresolved).not.toHaveBeenCalled(); expect(get(store.prompt)).toBeNull();
});
// TimerSync.test.ts
it("reloads the tracker, then the views", async () => { /* order recorded: ["tracker", "views"] */ });
// EventWiring.test.ts
it("routes backend events and stops listening", async () => {
  const stop = await wiring.start();
  events.emit("timer-changed", null); expect(timer.refresh).toHaveBeenCalledTimes(1);
  events.emit("idle-prompt", FakeIdleApi.prompt()); expect(get(idle.prompt)?.project_name).toBe("Platform API");
  stop(); expect(events.unlisteners.every((u) => u.mock.calls.length === 1)).toBe(true);
});
```

(Use the `ToastStore` readable and field names that `ReportsStore.test.ts` already asserts on.)
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the type and the three classes.
- [ ] **Step 4: Run them again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): idle store, timer sync and backend event wiring"`

---

### Task 11: Idle dialog, Settings preview button, Ctrl+Q and App wiring

**Files:**
- Create: `ui/src/screens/idle/IdleDialog.svelte`
- Modify: `ui/src/screens/settings/TrackingCard.svelte`, `ui/src/screens/settings/SettingsScreen.svelte`, `ui/src/App.svelte`
- Test: `ui/src/screens/idle/__tests__/IdleDialog.test.ts` (new), `ui/src/screens/settings/__tests__/SettingsScreen.test.ts`, `ui/src/__tests__/App.test.ts`

**Interfaces:**
- Consumes: Tasks 9–10; `Dialog` (`flush`), `Button` (`primary` / default).
- Produces:
  - **`IdleDialog.svelte`** `{ idle: IdleStore }`:
    - `Dialog` `open={$prompt !== null}`, `title={IDLE_TEXT.dialogLabel}`, `flush`, `maxWidth="460px"`, `onclose` → `idle.resolve("keep")` (Escape keeps the time: the safe choice);
    - inside: padding `22px 24px`, column gap 14px; `h2.h` 20px with `IDLE_TEXT.title(away_label)`; `p` muted (margin 0) with `IDLE_TEXT.body(since_label, project_name)`; a column of three full-width, centered buttons with gap 8px — primary `Keep the time`, then default `Remove the idle time and keep going` and `Remove it and stop the timer`.
  - **`TrackingCard`** `+ onpreviewidle: () => void`: a default `Button` `IDLE_TEXT.preview` after the top-bar switch, `align-self: flex-start` (mockup line 362). `SettingsScreen` `+ onpreviewidle` passes it through.
  - **`App.svelte`**:
    - `const idle = new IdleStore(new IdleService(), toasts, () => void timerSync.refresh())`;
    - `const timerSync = new TimerSync(trackerStore, views)`, where `views` is plan 6's `ViewReloader`, created before;
    - `const wiring = new EventWiring(new BackendEvents(), timerSync, idle)`;
    - `onMount`: also `void idle.load()` and `const stop = wiring.start()`, returning a cleanup that awaits `stop` and calls it;
    - `<svelte:window onkeydown={(e) => QuitShortcut.matches(e) && (e.preventDefault(), void appControl.quit())} />` (write it as a small named handler);
    - `<IdleDialog {idle} />` next to `<Toast>`;
    - Settings snippet `onpreviewidle={() => idle.preview(IdleSample.preview(Date.now(), get(trackerStore.running)))}`.

- [ ] **Step 1: Write the failing tests.**

```ts
// IdleDialog.test.ts
it("shows the mockup's prompt and resolves each choice", async () => {
  const { getByRole, getByText, queryByRole } = render(IdleDialog, { idle: store });
  store.show(FakeIdleApi.prompt()); await tick();
  expect(getByRole("dialog", { name: "You were away" })).toBeInTheDocument();
  expect(getByRole("heading", { name: "You were away for 12 min" })).toBeInTheDocument();
  expect(getByText("Your computer was idle since 14:20 while the timer was running on Platform API. What should happen to that time?")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Remove the idle time and keep going" }));
  expect(api.resolve).toHaveBeenCalledWith("trim"); expect(queryByRole("dialog")).toBeNull();
});
it("Escape keeps the time", async () => { /* show, press Escape -> api.resolve("keep") */ });
// SettingsScreen.test.ts
it("the preview button opens the sample prompt", async () => {
  await user.click(getByRole("button", { name: "Preview the idle prompt" })); expect(onpreviewidle).toHaveBeenCalled();
});
// App.test.ts — mockIPC(handler, { shouldMockEvents: true }); reply pending_idle: null, resolve_idle: FakeTrackerApi.view()
it("an idle-prompt event opens the dialog and Keep resolves it", async () => {
  const view = render(App);
  await emit("idle-prompt", FakeIdleApi.prompt());
  await view.findByRole("dialog", { name: "You were away" });
  await user.click(view.getByRole("button", { name: "Keep the time" }));
  expect(payloads[commands.lastIndexOf("resolve_idle")]).toEqual({ choice: "keep" });
});
it("a timer-changed event reloads the running timer", async () => {
  render(App); await waitFor(() => expect(count("get_running")).toBe(1));
  await emit("timer-changed", null); await waitFor(() => expect(count("get_running")).toBe(2));
});
it("Ctrl+Q quits", async () => { render(App); await user.keyboard("{Control>}q{/Control}"); expect(commands).toContain("quit_app"); });
it("Settings previews the idle prompt without calling the backend", async () => {
  // Settings -> "Preview the idle prompt" -> dialog shown with "your last project"; click "Remove it and stop the timer" -> no resolve_idle call
});
```

  Update the existing `SettingsScreen.test.ts` render helper to pass `onpreviewidle`.
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the dialog, the button, the prop and the App wiring.
- [ ] **Step 4: Run the three files again, one at a time, then `TrackerScreen.test.ts`.** Expected: PASS. Then `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): idle dialog, preview button, Ctrl+Q and event wiring"`

---

### Task 12: Mock backend for idle, quit and events

**Files:**
- Create: `ui/src/dev/MockIdle.ts`
- Modify: `ui/src/dev/MockBackend.ts`, `ui/src/dev/installMock.ts`, `ui/src/types/mock.ts` (+ `MockHooks`), `ui/src/constants/mock.ts` (`MOCK_IDLE_MINUTES = 12`)
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- Consumes: `MockDb`, `MockViews`, `MockTimer`, `IdleSample`.
- Produces:
  - `MockIdle(db, views, timer, now)`. Class comment: "sanctioned Rust-authoritative duplicate (ruling F12)" of `IdleService`.
    - `sample(): IdlePromptView | null`: `IdleSample.preview(now(), running)` for the running entry (null when nothing runs). It is remembered as the pending period, with `since = now − 12 min` and `back = now`.
    - `resolve(choice: IdleChoice): EntryView | null`: the Task 4 rules (keep; trim moves the start by 12 min, capped at now; stop at `since`, or discard when `since ≤ start`). Without a pending sample, or when the running entry changed, it throws the `MockError` for `invalid_input` with the stale text. It always clears the pending sample.
  - `MockBackend`:
    - handlers `[COMMANDS.pendingIdle]: () => null`, `[COMMANDS.resolveIdle]: (a) => idle.resolve(a.choice as IdleChoice)`, `[COMMANDS.quitApp]: () => null`;
    - `idleSample(): IdlePromptView | null` (public, for the dev hook).
  - `installMock()`:
    - `mockIPC(handler, { shouldMockEvents: true })`;
    - sets `window.tallyhourMock: MockHooks = { idle: () => void emit(EVENTS.idlePrompt, backend.idleSample()), tray: () => void emit(EVENTS.timerChanged, null) }`, so the visual check can drive both events.

- [ ] **Step 1: Write the failing test.**

```ts
it("resolves a sampled idle period like the Rust service", () => {
  let now = NOW; const backend = new MockBackend(() => now);
  const running = backend.handle("get_running", {}) as EntryView;            // the seed's timer, started 84 min before NOW
  expect(backend.idleSample()?.away_label).toBe("12 min");
  const kept = backend.handle("resolve_idle", { choice: "trim" }) as EntryView;
  expect(kept.start_utc_ms).toBe(running.start_utc_ms + 12 * 60_000);         // now 72 min before NOW
  expect(() => backend.handle("resolve_idle", { choice: "keep" })).toThrow();  // nothing pending
  backend.idleSample(); now += 1_000;                                          // since = NOW - 12 min
  const stopped = backend.handle("resolve_idle", { choice: "stop" }) as EntryView;
  expect(stopped.end_utc_ms).toBe(NOW - 12 * 60_000);
  expect(backend.handle("get_running", {})).toBeNull();
});
```

  The existing "handles every command in COMMANDS" test must pass with the three new commands.
- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/dev/__tests__/MockBackend.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** the class, the handlers, the hook type and `installMock`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(dev): idle and quit in the mock backend, mocked events"`

---

### Task 13: Visual check against the mockup and final checks

**Files:**
- Modify: only what the visual check shows is off, in Task 11 files.
- Create: screenshots in `.superpowers/sdd/2026-12-13-tallyhour-07-tray-idle-reminders/` (create the folder first).

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|MockIdle\|tallyhourMock" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900 in the dark theme. Open `docs/mockup/app.dc.html` in a second page.
  3. Compare in both pages: Settings → Tracking card → `Preview the idle prompt`, then the dialog. Check:
     - a 460px card with padding 22/24 and a 14px gap;
     - the 20px heading;
     - the muted body text;
     - the three stacked buttons (primary first), with an 8px gap;
     - the overlay;
     - that the button sits at the card's left under the four switches.
  4. Each preview choice closes the dialog with no toast. Escape closes it.
  5. Run `window.tallyhourMock.idle()` (evaluate_script) while the seed timer runs. Then:
     - "Remove the idle time and keep going" → the toast `Removed 12 min of idle time`, and the tracker clock drops by 12 minutes;
     - run it again, and "Remove it and stop the timer" → a `Saved …` toast and the timer stopped;
     - with no timer running, `idle()` emits nothing visible.
  6. Run `window.tallyhourMock.tray()` → the tracker reloads with no error toast.
  7. Fix deviations and re-run the affected component tests, one file at a time.
  8. Save `idle-dialog-dark.png`, `idle-dialog-light.png`, `idle-removed-toast-dark.png` and `settings-tracking-dark.png`.
  9. `list_network_requests`: nothing leaves `localhost`.
  10. Stop the dev server.
- [ ] **Step 3: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 4: Commit** the visual fixes, if any: `git add -A && git commit -m "fix(ui): idle dialog visual fixes"`. `.superpowers/sdd/` is git-ignored.
- [ ] **Step 5: Add the owner checks below to the ledger** with their status. Task 8's smoke result counts toward check 1.

---

## Owner manual checks (cannot be automated here; list them in the run's final summary)

1. **Ubuntu GNOME, X11 and Wayland sessions** (log out and pick "Ubuntu on Wayland" for the second):
   - the top-bar icon shows `● 0:00:05` ticking while tracking, and the icon alone when idle;
   - the menu matches `tray.dc.html`;
   - Stop and Start from the menu change the open window within a second;
   - Open shows the window, and Quit exits.
2. **Top-bar switch:** turning "Show the running timer in the top bar" off removes the label within a second. The menu header still shows the time.
3. **Close to tray:**
   - closing the window keeps the timer running in the tray;
   - relaunching from the app grid or the Dock focuses the window;
   - Ctrl+Q (Linux) and Cmd+Q (macOS) quit;
   - the window size and position come back after hide, quit and relaunch.
4. **Idle prompt:** set "Ask about idle time" to 1 min, start a timer, leave the machine 2–3 minutes, and come back. The window comes forward with the prompt. Try each of the three answers. Repeat on Wayland.
5. **Sleep:** with a timer running, suspend for 3 or more minutes and wake. The prompt covers the sleep.
6. **Start reminder:** on a weekday with no timer, set the reminder 1–2 minutes ahead. Exactly one notification arrives. Repeat with a timer running: none.
7. **Long timer:** set 1 h and keep a timer running past an hour; one notification arrives. Quit and relaunch with that entry still running; one notification arrives on start-up.
8. **macOS 13+ (Apple Silicon and Intel):**
   - `cargo clippy -p tallyhour -- -D warnings` (the macOS-only `mac_idle.rs` and template-icon code are not compiled on Linux);
   - the menu-bar title, and the template icon in light and dark menu bars;
   - the Dock icon reopens the hidden window;
   - notifications appear (allow them when asked, if asked);
   - the idle prompt works through `CGEventSource`.
9. **Vanilla GNOME without the AppIndicator extension** (if available, for example in a VM): no tray icon appears. Closing hides the window, and relaunching brings it back. This decides whether plan 9's README needs a "turn on AppIndicator" note.

**Hand-over to plan 9:**
- The `.deb` should depend on `libayatana-appindicator3-1`. Tray-icon loads it at run time.
- The README should note that the GNOME tray needs the AppIndicator extension (on by default in Ubuntu).

## Self-review

1. **Spec coverage:**
   - §12, the title, the two menus, the Settings switch, and the Linux and macOS behaviour: Tasks 1, 2 and 8, owner checks 1, 2 and 8. Tooltip and menu-header fallback: Task 1.
   - §13 idle (N minutes, three choices, Mutter D-Bus, macOS idle time): Tasks 3, 4, 7, 9–11.
   - §13 start reminder: Tasks 5 and 6.
   - §13 long-timer warning, including start-up (and §6.5): Tasks 5 and 6, D3.
   - §6.4 close to tray, quit from the tray or Cmd/Ctrl+Q, single instance: Task 8, D10, owner check 3.
   - §6.6 Idle prompt dialog: Task 11. Mockup preview button: Task 11.
   - §7.5 switches: already present (D2), and the runner reads them each tick (Task 6).
   - §1 "always visible, survives closing the window": Task 8.
   - Non-goals respected (D1). §11 one test file at a time: every run step.
2. **Step scan:**
   - Each code step names its files and signatures.
   - The rules with choices are fixed in the Interfaces blocks: the idle candidates and clamping, the reminder window, trim and stop arithmetic, the diff order.
   - Test values are computed: 5,045 s → `1:24:05`; 718 s → 12 min half up; 10:00→10:20 trim → start 09:20; UTC+3:30 10:00 → `13:30`; 18:05→08:40 → `14 h 35 min`.
3. **Type consistency:**
   - `TrayModel`, `TrayMenu` and `TrayChange` (Task 1) are used by Tasks 6 and 8;
   - `IdlePeriod` (Task 3) by Tasks 4 and 6; `IdlePromptView` and `IdleChoice` (Task 4) by Tasks 6 and 8–12;
   - `Notice` (Task 5) by Tasks 6 and 7; the ports (Task 6) are implemented in Tasks 7 and 8;
   - `TimerService::start_last` (Task 2) by Task 8; the `EVENTS` names match the Rust constants (Tasks 8 and 9);
   - `IdleStore`, `TimerSync` and `EventWiring` (Task 10) are wired in Task 11 and driven by the mock in Task 12.
4. **Review Focus:** item 1 → Tasks 3 and 6; item 2 → Tasks 4, 6 and 10; item 3 → Task 4; item 4 → Task 5; item 5 → Tasks 6 (tray read each tick), 10 and 11 (`timer-changed` → reload).
5. **Proportion:** the code blocks are test assertions and a few type declarations. Bodies are left to the implementer, except for the rule lists the tests cannot pin by themselves.
