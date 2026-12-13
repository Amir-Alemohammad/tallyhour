# Tallyhour Plan 6: Calendar — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Calendar placeholder with the mockup's week view: ‹ week ›, a 07:00–20:00 grid with seven day columns, day totals, one block per entry (overlaps side by side), the running timer as a live growing block, an empty-hour click that opens Add time prefilled with that day and hour, and a block click that opens Edit (the running block goes to the tracker).

**Architecture:**
- Rust builds the whole week. One command, `calendar_week(offset)`, returns a `CalendarWeekView`: 7 days (date, labels, today flag, finished minutes, total text) and every block already placed in **minutes from 07:00** (`top`, `height`), clipped to the window with `cut_top`/`cut_bottom` flags, and given a `column`/`columns` pair by one overlap rule. Placement is by local wall-clock time through `LocalZone`, so DST days and the zone are handled once, in Rust.
- **The running entry is placed by Rust and only grown by the UI.** Rust includes it like any entry, with its end taken as `now` at request time, so it joins the overlap layout and the clipping rules. It carries `live: { visible_minutes, limit_minutes }`; the UI adds the minutes elapsed since `as_of_utc_ms` (capped at `limit_minutes`) each tick, and adds the running minutes to that day's total like the tracker's live week total (ruling R9). Rejected alternative: the UI building the running block from `tracker.running` would duplicate the zone, clipping and column rules in TypeScript and could not take part in the overlap layout.
- The UI gets a `CalendarStore` (week offset, latest-wins loading, reload), small pure helpers (`CalendarLive`, `CalendarLayout`, `LiveMinutes`), the screen components, an Add mode for the shared `EntryEditor`, and a `ViewReloader` that reloads Reports and Calendar after any entry, project or tag change. The dev mock backend learns the command.

**Tech Stack:** as plans 2–5 (Rust 1.98.1, Tauri 2.13.1, ts-rs 12, chrono, Svelte 5.61 runes, Vite 8, Vitest 5 + Testing Library). No new dependencies.

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`. Sections 2 (Goals: "A calendar week view for seeing and adding entries"; Non-goals: no Timesheet — time is entered with the timer, manual mode or the calendar), 6.5, 6.6 (Calendar screen; Add/Edit entry dialog) and 7.1 (UTC storage, local days, an entry belongs to the local date it starts on). Visual source of truth: `docs/mockup/app.dc.html` (`CALENDAR` block, lines 133–160; logic in `calendarVals()`, `openNew()`, `span()`).

**Plan series:** plan 6 of 9. Starts from `main` after plan 5 (Exports) is merged; plan 5 changes `App.svelte` (`onexport`) and `ReportsHeader.svelte` — keep its changes when this plan edits those files. Out of scope: tray and top bar (plan 7), Clockify import and backup (plan 8). No drag-to-create or drag-to-move (not in the mockup).

## Global Constraints

- **All plan 1–4 Global Constraints still apply** (toolchain 1.98.1, exact pins, entry minutes rounded half up, an entry belongs to the local date it starts on, no native `<select>`/date/time controls, Svelte 5 runes, callback props `on<event>`, stores expose `Readable`s, snake_case command arguments, ts-rs export with `TS_RS_LARGE_INT = "number"`, generated files committed and never hand-edited).
- **Memory-limited machine** (hard rule):
  - Rust: one test file per command, `cargo test -p <crate> --test <file> -- --test-threads=1`. `.cargo/config.toml` keeps `jobs = 2`.
  - UI, from the repo root: `npx vitest run --config ui/vite.config.ts <one-test-file> --no-file-parallelism`.
  - Never a whole suite; CI runs the suites. Run `free -m` before the first Tauri compile of a session and stop under 3 GB available.
- **Clean code** (hard rule): one responsibility per file; Rust types in `types/`, constants in `constants/`, logic in `impl` blocks (test helpers in `tests/support/mod.rs`); TypeScript types in `types/`, constants in `constants/`, helpers as class methods; no duplicated logic.
- **Rust is the authority for placement and figures.** The UI never decides which day an entry is on, where it starts, how it is clipped or which column it takes. The UI only converts minutes to pixels and grows the running block. Only the dev mock duplicates the rules (ruling F12, with the class comment).
- **Grid (mockup):** window 07:00–20:00 (780 minutes), 40px per hour, 13 hour labels `07:00` … `19:00`, 13 one-hour slots per day, day header 34px, hour gutter 52px, `min-width: 780px` with horizontal scroll, block inset 3px left and right, 2px gap below a block, minimum drawn height 18px (= `CALENDAR_MIN_BLOCK_MINUTES` 30 minus the 2px gap).
- **Block look (mockup):** background `{color}33`, 3px left border in the project color, radius 6px, padding `4px 6px`, 11px text, line-height 1.3; label 600 weight with ellipsis; sub in mono muted. Label = the description, or the project name when the description is blank. Colors come from `EntryView.project_color` (`#8A949B` for no project).
- **Copy** (exact; mockup unless marked *plan*):
  - Header `Calendar`; arias `Previous week` / `Next week`; the middle button shows the week label (`Dec 7 – Dec 13, 2026`, from `Period::label`) and goes back to this week, *plan* title `This week`.
  - Hint: `Click an empty hour to add time there. Click a block to edit it.`
  - Day header `Mon 7` plus the total `2:30` (mono, `0:00` when empty); today's label in `var(--accent)`, others `var(--muted)`.
  - Slot aria `Add time on Mon, Dec 7 at 07:00`.
  - Block sub `09:00–10:30` (en dash, no spaces); running `running · 09:12–now`.
  - Dialogs: the existing `EntryDialog` titles (`Add time`, `Edit time entry`) and toasts (`MESSAGES.entryAdded`, `entryUpdated`, `entryDeleted` + Undo).
- **Layout rule (overlaps):** blocks are drawn over their *displayed* extent `[top, top + height)` (so two 5-minute entries 5 minutes apart, both drawn 30 minutes tall, count as overlapping). Sort by `(top asc, height desc, start_utc_ms asc, id asc)`; a cluster is a maximal run of blocks where each one starts before the cluster's furthest bottom; inside a cluster each block takes the first column whose last block ends at or before its top, else a new column; every block of the cluster gets `columns` = the cluster's column count. Touching blocks (`bottom == top`) do not overlap.
- **Clipping rule:** with `s`/`e` the local wall-clock start/end minute of the entry's start day (`e = 1440` when the local end falls on a later date; `e = s` when the wall clock goes backwards across a fall-back change): `cut_top = s < 420`, `cut_bottom = e > 1200`; visible part `[clamp(s), clamp(e)]` within `[420, 1200]` minus 420. If the visible part is shorter than 30 minutes the block is drawn 30 minutes tall at `min(visible_top, 750)` — so an entry wholly before 07:00 sits at the top edge, one wholly after 20:00 (or starting after 20:00 and crossing midnight) at the bottom edge, and **no entry is ever hidden**. Cut edges are drawn dashed (CSS classes `cut-top` / `cut-bottom`).
- **DST:** blocks sit by local wall-clock time; the day total and the `H:MM` text use real elapsed minutes. On a change day a block's height can differ from its duration by the shift; that is accepted.

## Review Focus

1. **Entries outside 07:00–20:00** (an early 05:00–06:30 session, a late 22:00–01:30 deploy): the mockup hides them, which would make them impossible to see or edit from the calendar. They must show as a minimum-height block at the window edge with a dashed cut edge, clickable to edit, and still count in the day total. Tests in Tasks 1 and 3.
2. **Overlapping entries** (an imported or hand-entered double booking, or the running timer started inside a saved entry): every block stays visible and clickable side by side; none covers another. Tests in Tasks 2, 3 and 8.
3. **An entry near midnight in a non-UTC zone:** an entry at 21:00 UTC on Sunday Dec 6 is Monday 00:30 in UTC+3:30 and must be on Monday of the Dec 7 week, not on the previous week. An entry from Monday 23:00 to Tuesday 01:00 sits on Monday only, cut at the bottom, and Monday's total holds all 2:00 of it. Test in Task 3.
4. **The running block while the screen stays open:** it grows every second up to 20:00 and no further; the running day's total ticks; stopping, discarding or editing the entry from anywhere (tracker, Undo toast, later the tray) reloads the calendar so a stale block never stays. Tests in Tasks 6, 7 and 8.
5. **Fast ‹ › clicking:** answers can arrive out of order; the grid must show the week of the last click, never an older one. Test in Task 5.

---

## File structure

```
crates/tallyhour-core/
  src/labels.rs                      DateLabels::weekday_number ("Mon 7")
  tests/labels.rs
src-tauri/src/
  constants/mod.rs                   calendar constants
  types/calendar_week_view.rs        CalendarWeekView, CalendarDayView, CalendarBlockView, HourSlotView, LiveGrowth (ts)
  types/block_span.rs                BlockSpan (internal)
  types/column_slot.rs               ColumnSlot (internal)
  views/calendar_window.rs           CalendarWindow: hours, window size, clipping
  views/column_layout.rs             ColumnLayout: the overlap rule
  views/calendar_block_mapper.rs     one entry -> CalendarBlockView
  views/calendar_week_mapper.rs      entries -> CalendarWeekView
  services/calendar_service.rs       loads the week (finished + running)
  commands/calendar.rs               calendar_week(offset)
  app/command_registry.rs            (+1)
src-tauri/tests/
  calendar_layout.rs  calendar_view.rs  calendar_service.rs  ipc.rs  support/mod.rs (+ DstZone)
ui/src/
  types/generated/*.ts               new ts-rs output
  types/api.ts (+ CalendarApi)  types/reload.ts (Reloadable)
  constants/commands.ts  constants/calendar.ts  constants/mock.ts
  services/CalendarWeekService.ts  LiveMinutes.ts  CalendarLive.ts  CalendarLayout.ts  WeekTotal.ts (on LiveMinutes)  EntryForm.ts (+ forSlot)
  stores/CalendarStore.ts  ViewReloader.ts  CatalogSync.ts (+ onchange)  TrackerStore.ts (adding, onchange on timer actions)
  styles/controls.css                shared .btn.step (moved from ReportsHeader)
  screens/calendar/CalendarScreen.svelte  CalendarHeader.svelte  HourGutter.svelte  DayColumn.svelte  CalendarBlock.svelte
  screens/tracker/EntryEditor.svelte (Add mode)  screens/reports/ReportsHeader.svelte (drops its .step rule)
  layout/AppShell.svelte (+ calendar snippet, placeholder removed)  App.svelte
  screens/PlaceholderScreen.svelte   deleted; constants/nav.ts loses PLACEHOLDER_TEXT
  dev/MockBlockLayout.ts  MockCalendarWeek.ts  MockBackend.ts
  test/CalendarFixture.ts            shared CalendarWeekView builder for UI tests
  **/__tests__/*.test.ts, stores/__tests__/support/FakeCalendarApi.ts
.superpowers/sdd/2026-12-13-tallyhour-06-calendar/*.png   screenshots (Task 11)
```

**Plan-4 deferred minors folded in:** none of the plan-4 ledger minors touch the calendar, `EntryEditor`, `TrackerStore` or `AppShell`. Two latent gaps found while planning are fixed here because the calendar depends on them: `TrackerStore`'s `onchange` did not fire after timer actions (stop, start, discard, continue, manual add — so an open Reports or Calendar view went stale; Task 7), and the `.step` arrow-button rule lives only inside `ReportsHeader` (the calendar needs the same rule; Task 8 moves it to `controls.css`).

---

### Task 1: Calendar window, view types and the core day label

**Files:**
- Modify: `crates/tallyhour-core/src/labels.rs`, `src-tauri/src/constants/mod.rs`, `src-tauri/src/types/mod.rs`, `src-tauri/src/views/mod.rs`
- Create: `src-tauri/src/types/{calendar_week_view,block_span}.rs`, `src-tauri/src/views/calendar_window.rs`
- Test: `crates/tallyhour-core/tests/labels.rs` (new), `src-tauri/tests/calendar_layout.rs` (new)

**Interfaces:**
- Produces:
  - Core: `DateLabels::weekday_number(date: NaiveDate) -> String` → `"Mon 7"` (uses `WEEKDAY_ABBREVIATIONS`).
  - Constants (`// Calendar`): `CALENDAR_FIRST_HOUR: i64 = 7`, `CALENDAR_END_HOUR: i64 = 20`, `CALENDAR_MIN_BLOCK_MINUTES: i64 = 30`, `MINUTES_PER_DAY: i64 = 1440`, `CALENDAR_TIME_SEPARATOR: &str = "–"`, `CALENDAR_RUNNING_PREFIX: &str = "running · "`, `CALENDAR_RUNNING_END: &str = "now"`, `MAX_WEEK_OFFSET: i32 = 10_000`. Hours use core's `MINUTES_PER_HOUR`.
  - `types/calendar_week_view.rs` (all `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)] #[ts(export)]`):
    ```rust
    pub struct HourSlotView { pub from: String, pub to: String }
    pub struct LiveGrowth { pub visible_minutes: i64, pub limit_minutes: i64 }
    pub struct CalendarBlockView {
        pub entry: EntryView, pub label: String, pub sub: String, pub color: String,
        pub top: i64, pub height: i64, pub column: u32, pub columns: u32,
        pub cut_top: bool, pub cut_bottom: bool, pub live: Option<LiveGrowth>,
    }
    pub struct CalendarDayView {
        pub date: String, pub label: String, pub long_label: String, pub today: bool,
        pub finished_minutes: i64, pub total_label: String, pub blocks: Vec<CalendarBlockView>,
    }
    pub struct CalendarWeekView {
        pub offset: i32, pub label: String, pub window_minutes: i64,
        pub hours: Vec<HourSlotView>, pub days: Vec<CalendarDayView>, pub as_of_utc_ms: i64,
    }
    ```
  - `types/block_span.rs` (internal, no TS): `pub struct BlockSpan { pub top: i64, pub height: i64, pub visible: i64, pub cut_top: bool, pub cut_bottom: bool }` (`Debug, Clone, Copy, PartialEq, Eq`).
  - `views/calendar_window.rs`, `pub struct CalendarWindow;`:
    - `minutes() -> i64` → 780;
    - `hours() -> Vec<HourSlotView>` → 13 slots `07:00–08:00` … `19:00–20:00`;
    - `span(day: NaiveDate, start: NaiveDateTime, end: NaiveDateTime) -> BlockSpan` — the Clipping rule of Global Constraints, `top`/`height` already include the minimum height, `visible` is the clipped length before the minimum (may be 0);
    - `growth(span: &BlockSpan) -> LiveGrowth` → `{ visible_minutes: span.visible, limit_minutes: minutes() - span.top }`.
    Minutes of day are whole minutes, seconds floored.

- [ ] **Step 1: Write the failing tests.**

```rust
// crates/tallyhour-core/tests/labels.rs
#[test]
fn weekday_number_reads_mon_7() {
    assert_eq!(DateLabels::weekday_number(d(2026, 12, 7)), "Mon 7");
    assert_eq!(DateLabels::weekday_number(d(2026, 12, 13)), "Sun 13");
}

// src-tauri/tests/calendar_layout.rs — `at(d, h, m)` = local NaiveDateTime helper added to support
fn span(start: (u32, u32, u32), end: (u32, u32, u32)) -> BlockSpan {
    // (day-of-December, hour, minute); the entry's day is December 8
    CalendarWindow::span(d(2026, 12, 8), at(d(2026, 12, start.0), start.1, start.2), at(d(2026, 12, end.0), end.1, end.2))
}
fn bs(top: i64, height: i64, visible: i64, cut_top: bool, cut_bottom: bool) -> BlockSpan { BlockSpan { top, height, visible, cut_top, cut_bottom } }

#[test]
fn window_hours_and_size() {
    let hours = CalendarWindow::hours();
    assert_eq!((hours.len(), CalendarWindow::minutes()), (13, 780));
    assert_eq!((hours[0].from.as_str(), hours[0].to.as_str()), ("07:00", "08:00"));
    assert_eq!((hours[12].from.as_str(), hours[12].to.as_str()), ("19:00", "20:00"));
}

#[test]
fn inside_and_partly_outside_the_window() {
    assert_eq!(span((8, 9, 0), (8, 10, 30)), bs(120, 90, 90, false, false));
    assert_eq!(span((8, 6, 0), (8, 8, 0)), bs(0, 60, 60, true, false));
    assert_eq!(span((8, 19, 0), (8, 21, 0)), bs(720, 60, 60, false, true));
    assert_eq!(span((8, 18, 0), (9, 2, 0)), bs(660, 120, 120, false, true)); // crosses midnight
}

#[test]
fn wholly_outside_or_short_entries_get_the_minimum_at_the_edge() {
    assert_eq!(span((8, 5, 0), (8, 6, 30)), bs(0, 30, 0, true, false));
    assert_eq!(span((8, 22, 0), (9, 1, 30)), bs(750, 30, 0, false, true));
    assert_eq!(span((8, 10, 0), (8, 10, 5)), bs(180, 30, 5, false, false));
    assert_eq!(span((8, 19, 50), (8, 19, 58)), bs(750, 30, 8, false, false));
}

#[test]
fn a_wall_clock_that_goes_backwards_does_not_panic() {
    // fall-back: 02:30 first pass to 02:15 second pass
    assert_eq!(span((8, 2, 30), (8, 2, 15)), bs(0, 30, 0, true, false));
}

#[test]
fn growth_is_bounded_by_the_window_end() {
    let s = span((8, 9, 12), (8, 10, 12));
    assert_eq!(CalendarWindow::growth(&s), LiveGrowth { visible_minutes: 60, limit_minutes: 648 });
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour-core --test labels -- --test-threads=1`, then `cargo test -p tallyhour --test calendar_layout -- --test-threads=1`. Expected: FAIL (not defined).
- [ ] **Step 3: Implement** `weekday_number`, the constants, the two type files (registered in `types/mod.rs`) and `CalendarWindow` (registered in `views/mod.rs`); add `at(date, h, m) -> NaiveDateTime` to `src-tauri/tests/support/mod.rs`.
- [ ] **Step 4: Run both files again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): calendar window clipping and week view types"`

---

### Task 2: Overlap column layout

**Files:**
- Create: `src-tauri/src/types/column_slot.rs`, `src-tauri/src/views/column_layout.rs`
- Modify: `src-tauri/src/types/mod.rs`, `src-tauri/src/views/mod.rs`
- Test: `src-tauri/tests/calendar_layout.rs`

**Interfaces:**
- Produces:
  - `pub struct ColumnSlot { pub column: u32, pub columns: u32 }` (`Debug, Clone, Copy, PartialEq, Eq`; internal).
  - `ColumnLayout::assign(extents: &[(i64, i64)]) -> Vec<ColumnSlot>` — `(top, bottom)` per block, result **in input order**; the Layout rule of Global Constraints, with input index as the final tie-break (the caller passes blocks already sorted by `start_utc_ms`, `id`).

- [ ] **Step 1: Write the failing tests** (same file as Task 1; `cs(c, n)` builds a `ColumnSlot`).

```rust
#[test]
fn touching_blocks_share_one_column() {
    assert_eq!(ColumnLayout::assign(&[(0, 60), (60, 120)]), vec![cs(0, 1), cs(0, 1)]);
}

#[test]
fn a_chain_of_overlaps_is_one_cluster() {
    assert_eq!(ColumnLayout::assign(&[(0, 120), (30, 90), (60, 180)]), vec![cs(0, 3), cs(1, 3), cs(2, 3)]);
    assert_eq!(ColumnLayout::assign(&[(0, 120), (30, 60), (90, 150)]), vec![cs(0, 2), cs(1, 2), cs(1, 2)]);
}

#[test]
fn separate_clusters_keep_their_own_width() {
    assert_eq!(ColumnLayout::assign(&[(0, 60), (30, 90), (200, 260)]), vec![cs(0, 2), cs(1, 2), cs(0, 1)]);
}

#[test]
fn input_order_and_ties() {
    assert_eq!(ColumnLayout::assign(&[(0, 60), (0, 60)]), vec![cs(0, 2), cs(1, 2)]);
    // the taller block of two with the same top goes first
    assert_eq!(ColumnLayout::assign(&[(0, 30), (0, 90)]), vec![cs(1, 2), cs(0, 2)]);
    assert_eq!(ColumnLayout::assign(&[(200, 260), (0, 60)]), vec![cs(0, 1), cs(0, 1)]);
    assert!(ColumnLayout::assign(&[]).is_empty());
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test calendar_layout -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement `ColumnLayout::assign`.** Sort indices by `(top, Reverse(bottom - top), index)`; sweep clusters; first-fit columns; write slots back by index.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): side-by-side layout for overlapping calendar blocks"`

---

### Task 3: Block and week mappers

**Files:**
- Create: `src-tauri/src/views/{calendar_block_mapper,calendar_week_mapper}.rs`
- Modify: `src-tauri/src/views/mod.rs`, `src-tauri/tests/support/mod.rs` (+ `DstZone`)
- Test: `src-tauri/tests/calendar_view.rs` (new)

**Interfaces:**
- Consumes: Tasks 1–2; `EntryViewMapper::map`, `DateLabels::{weekday_number, weekday_day}`, `Period::label`, `DurationFormat::hm`, `TimeEntry::minutes`.
- Produces:
  - `CalendarBlockMapper<'a>::new(mapper: &'a EntryViewMapper<'a>, zone: &'a dyn LocalZone)`; `block(&self, entry: &TimeEntry, day: NaiveDate, now_ms: i64) -> CalendarBlockView` — end = `entry.end_utc_ms` or, while running, `max(now_ms, start)`; `span` from `CalendarWindow::span` on local times; label = trimmed description or `project_name`; sub `{from}–{to}` or `running · {from}–now`; `live = Some(CalendarWindow::growth(..))` only when running; `column 0`, `columns 1` until the week mapper lays out.
  - `CalendarWeekMapper<'a>::new(mapper: &'a EntryViewMapper<'a>, zone: &'a dyn LocalZone, today: NaiveDate, now_ms: i64)`; `map(&self, offset: i32, monday: NaiveDate, entries: &[TimeEntry]) -> CalendarWeekView`:
    - days Monday..Sunday; an entry goes to the day of `zone.local(start).date()`; entries outside the week are ignored;
    - per day: blocks sorted by `(start_utc_ms, id)`, columns from `ColumnLayout::assign` over `(top, top + height)`, then output sorted by `(top, column)`; `finished_minutes` = sum of `TimeEntry::minutes()` (running adds nothing); `total_label` = `DurationFormat::hm(finished_minutes)`; `date` `YYYY-MM-DD`; `label` = `weekday_number`; `long_label` = `weekday_day`; `today` = `date == today`;
    - week: `label` = `Period::new(monday, sunday).label()`, `window_minutes` and `hours` from `CalendarWindow`, `as_of_utc_ms = now_ms`.
  - `tests/support/mod.rs`: `pub struct DstZone { switch_utc_ms: i64, before_minutes: i32, after_minutes: i32 }` with `new(..)` implementing `LocalZone` (offset by which side of the switch the instant is on; `utc_ms` tries the before-offset first).

- [ ] **Step 1: Write the failing tests** (zone `FixedOffsetZone::new(210)`, `CatalogLookup::new(projects(), tags())`, monday `d(2026,12,7)`, today `d(2026,12,9)`, now `utc(2026,12,9,6,42)` = local 10:12; `week(entries)` and `week_in(zone, monday, entries)` helpers in the file build the mapper and call `map(0, monday, entries)`; comment-only bodies elsewhere in this plan must become real assertions, as in plan 4's ruling F11).

```rust
#[test]
fn days_labels_and_week_frame() {
    let w = week(&[]);
    assert_eq!((w.label.as_str(), w.days.len(), w.hours.len(), w.window_minutes, w.as_of_utc_ms), ("Dec 7 – Dec 13, 2026", 7, 13, 780, utc(2026, 12, 9, 6, 42)));
    assert_eq!((w.days[0].date.as_str(), w.days[0].label.as_str(), w.days[0].long_label.as_str()), ("2026-12-07", "Mon 7", "Mon, Dec 7"));
    assert_eq!(w.days.iter().map(|d| d.today).collect::<Vec<_>>(), [false, false, true, false, false, false, false]);
    assert_eq!(w.days[6].total_label, "0:00");
}

#[test]
fn places_blocks_with_labels_colors_and_columns() {
    let mut blank = entry(6, utc(2026, 12, 10, 10, 30), Some(utc(2026, 12, 10, 11, 30)), Some(1), &[]);
    blank.description = "  ".into();
    let w = week(&[
        entry(1, utc(2026, 12, 8, 5, 30), Some(utc(2026, 12, 8, 7, 0)), Some(1), &[]),   // Tue 09:00–10:30
        entry(4, utc(2026, 12, 8, 6, 30), Some(utc(2026, 12, 8, 7, 30)), None, &[]),     // Tue 10:00–11:00
        blank,                                                                          // Thu 14:00–15:00
    ]);
    let tue = &w.days[1];
    let first = &tue.blocks[0];
    assert_eq!((first.label.as_str(), first.sub.as_str(), first.color.as_str()), ("entry 1", "09:00–10:30", "#4C8DFF"));
    assert_eq!((first.top, first.height, first.column, first.columns), (120, 90, 0, 2));
    assert_eq!((tue.blocks[1].color.as_str(), tue.blocks[1].column, tue.blocks[1].columns), ("#8A949B", 1, 2));
    assert_eq!((tue.finished_minutes, tue.total_label.as_str()), (150, "2:30"));
    assert_eq!(w.days[3].blocks[0].label, "Platform API");
}

#[test]
fn local_start_date_decides_the_day_and_midnight_crossers_are_cut() {
    let w = week(&[
        entry(2, utc(2026, 12, 7, 19, 30), Some(utc(2026, 12, 7, 21, 30)), None, &[]),  // Mon 23:00 – Tue 01:00
        entry(3, utc(2026, 12, 6, 21, 0), Some(utc(2026, 12, 6, 21, 45)), None, &[]),   // Sun UTC = Mon 00:30–01:15 local
        entry(7, utc(2026, 12, 13, 21, 0), Some(utc(2026, 12, 13, 22, 0)), None, &[]),  // next Monday 00:30 local: not this week
    ]);
    let mon = &w.days[0];
    assert_eq!(mon.blocks.len(), 2);
    assert_eq!((mon.blocks[0].top, mon.blocks[0].height, mon.blocks[0].cut_top), (0, 30, true));
    assert_eq!((mon.blocks[1].top, mon.blocks[1].cut_bottom, mon.blocks[1].sub.as_str()), (750, true, "23:00–01:00"));
    assert_eq!(mon.total_label, "2:45");
    assert!(w.days[1].blocks.is_empty());
    assert_eq!(w.days.iter().map(|d| d.blocks.len()).sum::<usize>(), 2);
}

#[test]
fn the_running_entry_is_a_live_block_without_finished_minutes() {
    let w = week(&[entry(5, utc(2026, 12, 9, 5, 42), None, Some(1), &[])]);  // Wed 09:12
    let block = &w.days[2].blocks[0];
    assert_eq!((block.sub.as_str(), block.top, block.height), ("running · 09:12–now", 132, 60));
    assert_eq!(block.live, Some(LiveGrowth { visible_minutes: 60, limit_minutes: 648 }));
    assert_eq!((w.days[2].finished_minutes, w.days[2].total_label.as_str()), (0, "0:00"));
}

#[test]
fn the_running_block_takes_part_in_the_overlap_layout() {
    let w = week(&[
        entry(1, utc(2026, 12, 9, 5, 30), Some(utc(2026, 12, 9, 7, 0)), None, &[]),  // Wed 09:00–10:30
        entry(5, utc(2026, 12, 9, 5, 42), None, None, &[]),                           // running from 09:12
    ]);
    assert_eq!(w.days[2].blocks.iter().map(|b| (b.column, b.columns)).collect::<Vec<_>>(), [(0, 2), (1, 2)]);
}

#[test]
fn dst_days_use_wall_clock_positions_and_real_totals() {
    // spring forward at 01:00 UTC on Sun Mar 29 2026, +60 -> +120; week Mar 23–29
    let spring = DstZone::new(utc(2026, 3, 29, 1, 0), 60, 120);
    let w = week_in(&spring, d(2026, 3, 23), &[
        entry(1, utc(2026, 3, 29, 0, 30), Some(utc(2026, 3, 29, 1, 30)), None, &[]),  // 01:30 -> 03:30 wall, 60 real
        entry(2, utc(2026, 3, 29, 6, 0), Some(utc(2026, 3, 29, 7, 0)), None, &[]),    // 08:00–09:00
    ]);
    let sun = &w.days[6];
    assert_eq!((sun.blocks[0].top, sun.blocks[0].cut_top, sun.blocks[1].top, sun.blocks[1].height), (0, true, 60, 60));
    assert_eq!(sun.total_label, "2:00");
    // fall back at 01:00 UTC on Sun Oct 25 2026, +120 -> +60; 02:30 first pass to 02:15 second pass
    let fall = DstZone::new(utc(2026, 10, 25, 1, 0), 120, 60);
    let w = week_in(&fall, d(2026, 10, 19), &[entry(3, utc(2026, 10, 25, 0, 30), Some(utc(2026, 10, 25, 1, 15)), None, &[])]);
    assert_eq!((w.days[6].blocks[0].top, w.days[6].blocks[0].height, w.days[6].total_label.as_str()), (0, 30, "0:45"));
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour --test calendar_view -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** `DstZone`, `CalendarBlockMapper`, `CalendarWeekMapper`.
- [ ] **Step 4: Run it again.** Expected: PASS. Rerun `calendar_layout` and `views`, one at a time.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): calendar week mapper with live running block"`

---

### Task 4: Calendar service, command and generated types

**Files:**
- Create: `src-tauri/src/services/calendar_service.rs`, `src-tauri/src/commands/calendar.rs`
- Modify: `src-tauri/src/services/mod.rs`, `src-tauri/src/commands/mod.rs`, `src-tauri/src/app/command_registry.rs`, `ui/src/types/generated/` (regenerated)
- Test: `src-tauri/tests/calendar_service.rs` (new), `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Task 3; `EntriesInPeriod::finished`, `EntryRepo::running`, `ViewFactory::load(..).mapper()`, `WorkCalendar::monday_of`, `Now`.
- Produces:
  - `CalendarService<'a>::new(db: &'a Database, zone: &'a dyn LocalZone)`; `week(&self, offset: i32, now: Now) -> Result<CalendarWeekView, AppError>`: offset clamped to `±MAX_WEEK_OFFSET` (the clamped value is returned in `view.offset`); monday = `monday_of(now.today) + 7 × offset` days; entries = finished entries of the week plus the running entry when its local start date is in the week.
  - Command `calendar_week(offset: i32) -> CalendarWeekView` in `commands/calendar.rs` (`state.with_db`, `SystemZone`, `Now::system()`), registered in `CommandRegistry`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/calendar_service.rs — db = migrated(), zone = FixedOffsetZone::new(210)
fn now() -> Now { Now { utc_ms: utc(2026, 12, 9, 6, 42), today: d(2026, 12, 9) } }

#[test]
fn this_week_holds_saved_entries_and_the_running_one() {
    // EntryService::create "Spec" 2026-12-08 09:00–10:30 and "Old" 2026-12-01 09:00–10:00;
    // TimerService::start(&fields("Live"), utc(2026, 12, 9, 5, 42))
    let w = CalendarService::new(&db, &zone).week(0, now()).unwrap();
    assert_eq!((w.offset, w.label.as_str()), (0, "Dec 7 – Dec 13, 2026"));
    assert_eq!(w.days[1].blocks[0].label, "Spec");
    assert!(w.days[2].blocks[0].live.is_some());
    assert_eq!(w.days.iter().map(|d| d.blocks.len()).sum::<usize>(), 2);
}

#[test]
fn other_weeks_by_offset() {
    let svc = CalendarService::new(&db, &zone);   // same data as above
    let last = svc.week(-1, now()).unwrap();
    assert_eq!((last.label.as_str(), last.days[1].blocks[0].label.as_str()), ("Nov 30 – Dec 6, 2026", "Old"));
    assert!(last.days.iter().flat_map(|d| &d.blocks).all(|b| b.live.is_none()));
    let next = svc.week(1, now()).unwrap();
    assert_eq!(next.label, "Dec 14 – Dec 20, 2026");
    assert!(next.days.iter().all(|d| d.blocks.is_empty()));
}

#[test]
fn huge_offsets_are_clamped() {
    let w = CalendarService::new(&migrated(), &zone).week(i32::MAX, now()).unwrap();
    assert_eq!(w.offset, 10_000);
}

// tests/ipc.rs
#[test]
fn calendar_week_command_round_trip() {
    let dir = tempdir();
    let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    let w: CalendarWeekView = ipc.call("calendar_week", json!({ "offset": -1 }));
    assert_eq!((w.offset, w.days.len(), w.hours.len(), w.window_minutes), (-1, 7, 13, 780));
    assert!(w.days[0].label.starts_with("Mon "));
}
```

- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test calendar_service -- --test-threads=1`, then `--test ipc`. Expected: FAIL.
- [ ] **Step 3: Implement** the service, the command and the registry entry.
- [ ] **Step 4: Run both again, one at a time.** Expected: PASS.
- [ ] **Step 5: Regenerate and lint.** `pnpm types`, then `pnpm lint:rust`. Expected new files in `ui/src/types/generated/`: `CalendarWeekView`, `CalendarDayView`, `CalendarBlockView`, `HourSlotView`, `LiveGrowth`. No `bigint`. Clippy and fmt clean.
- [ ] **Step 6: Commit.** `git commit -m "feat(app): calendar_week command"`

---

### Task 5: UI bridge and the calendar store

**Files:**
- Create: `ui/src/services/CalendarWeekService.ts`, `ui/src/stores/CalendarStore.ts`, `ui/src/stores/__tests__/support/FakeCalendarApi.ts`, `ui/src/test/CalendarFixture.ts`
- Modify: `ui/src/constants/commands.ts` (`calendarWeek: "calendar_week"`), `ui/src/types/api.ts`
- Test: `ui/src/stores/__tests__/CalendarStore.test.ts` (new), `ui/src/services/__tests__/TauriBridge.test.ts` (rerun if it checks command names)

**Interfaces:**
- Produces:
  - `interface CalendarApi { week(offset: number): Promise<CalendarWeekView> }`; `CalendarWeekService implements CalendarApi` → `TauriBridge.invoke(COMMANDS.calendarWeek, { offset })`.
  - `CalendarStore(api: CalendarApi, toasts: ToastStore)`:
    - `view: Readable<CalendarWeekView | null>`, `offset: Readable<number>` (starts 0; survives leaving and re-entering the screen, as the mockup's `calOffset`);
    - `load(): Promise<void>` fetches the current offset and marks the store loaded; `reload(): Promise<void>` fetches only once loaded;
    - `shift(direction: ShiftDirection): Promise<void>` (offset += direction, synchronously, then fetch); `thisWeek(): Promise<void>` (offset = 0, fetch);
    - latest wins: a `requestCount` as in `ReportsStore.fetch`; failures go through `ErrorReporter` and leave the view as it was.
  - `CalendarFixture.week(patch?: Partial<CalendarWeekView>): CalendarWeekView` and `CalendarFixture.AS_OF` (`Date.UTC(2026, 11, 9, 6, 42)`): the Task 3 week — Tue `Sprint` 09:00–10:30 (`top 120, height 90, column 0, columns 2`, `FakeTrackerApi.view({ id: 1, description: "Sprint" })`) and `entry 4` 10:00–11:00 (`top 180, height 60, column 1, columns 2`); Wed running block (entry start `AS_OF − 60 min`, `top 132, height 60, live { visible_minutes: 60, limit_minutes: 648 }`, sub `running · 09:12–now`); Wed `today`; totals `2:30` Tue, `0:00` elsewhere; 13 hours.
  - `FakeCalendarApi implements CalendarApi`: `week = vi.fn().mockResolvedValue(CalendarFixture.week())`.

- [ ] **Step 1: Write the failing tests.**

```ts
it("loads this week once loaded is asked for, and reload waits for load", async () => {
  const api = new FakeCalendarApi(); const store = new CalendarStore(api, new ToastStore());
  await store.reload(); expect(api.week).not.toHaveBeenCalled();
  await store.load(); expect(api.week).toHaveBeenCalledWith(0); expect(get(store.view)?.label).toBe("Dec 7 – Dec 13, 2026");
  await store.reload(); expect(api.week).toHaveBeenLastCalledWith(0);
});
it("shifts by weeks and returns to this week", async () => {
  await store.load(); await store.shift(-1); await store.shift(-1);
  expect(api.week).toHaveBeenLastCalledWith(-2); expect(get(store.offset)).toBe(-2);
  await store.thisWeek(); expect(api.week).toHaveBeenLastCalledWith(0);
});
it("keeps the answer of the last click when answers arrive out of order", async () => {
  // first shift(1) resolves after the second: week(1) -> deferred A, week(2) -> deferred B
  const first = store.shift(1); const second = store.shift(1);
  resolveB(CalendarFixture.week({ offset: 2, label: "Dec 21 – Dec 27, 2026" })); await second;
  resolveA(CalendarFixture.week({ offset: 1, label: "Dec 14 – Dec 20, 2026" })); await first;
  expect(get(store.view)?.label).toBe("Dec 21 – Dec 27, 2026");
});
it("a failed fetch toasts and keeps the shown week", async () => {
  await store.load(); api.week.mockRejectedValueOnce({ code: "database", message: "disk full" });
  await store.shift(1); expect(get(store.view)?.offset).toBe(0); expect(get(toasts.current)).not.toBeNull();
});
```

  (Use the `ToastStore` readable name that `ReportsStore.test.ts` already asserts on.)
- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/stores/__tests__/CalendarStore.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** the API type, service, fake, fixture and store.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): calendar store and bridge"`

---

### Task 6: Live growth and pixel layout helpers

**Files:**
- Create: `ui/src/services/{LiveMinutes,CalendarLive,CalendarLayout}.ts`, `ui/src/constants/calendar.ts`
- Modify: `ui/src/services/WeekTotal.ts` (uses `LiveMinutes`)
- Test: `ui/src/services/__tests__/{LiveMinutes,CalendarLive,CalendarLayout}.test.ts` (new), `ui/src/services/__tests__/WeekTotal.test.ts` (rerun)

**Interfaces:**
- Produces:
  - `constants/calendar.ts`: `PX_PER_HOUR = 40`, `BLOCK_GAP_PX = 2`, `BLOCK_INSET_PX = 3`, and `CALENDAR_TEXT = { title: "Calendar", hint: "Click an empty hour to add time there. Click a block to edit it.", previousWeek: "Previous week", nextWeek: "Next week", thisWeek: "This week", slotAria: (day: string, from: string) => \`Add time on ${day} at ${from}\` }`.
  - `LiveMinutes.since(startMs: number, nowMs: number): number` — whole minutes, half up, never negative. `WeekTotal.live` uses it (same results).
  - `CalendarLive.height(block: CalendarBlockView, asOfMs: number, nowMs: number): number` — `block.height` when `live` is null; else `max(block.height, min(live.limit_minutes, live.visible_minutes + (nowMs − asOfMs) / MS_PER_MINUTE))` (fractional minutes allowed; elapsed never negative).
  - `CalendarLive.dayTotal(day: CalendarDayView, nowMs: number): string` — `day.total_label` unless a block of the day is live, then `DurationText.hm(day.finished_minutes + LiveMinutes.since(block.entry.start_utc_ms, nowMs))`.
  - `CalendarLayout.px(minutes: number): number` (= minutes × 40 / 60); `gridHeight(windowMinutes: number): number`; `blockStyle(block: CalendarBlockView, heightMinutes: number): string` → `top: {px(top)}px; height: {px(h) − 2}px; left: calc({100·column/columns}% + 3px); width: calc({100/columns}% - 6px)`.

- [ ] **Step 1: Write the failing tests.**

```ts
// LiveMinutes.test.ts
it("rounds half up and never goes negative", () => {
  expect(LiveMinutes.since(0, 29_999)).toBe(0); expect(LiveMinutes.since(0, 30_000)).toBe(1);
  expect(LiveMinutes.since(60_000, 0)).toBe(0);
});
// CalendarLive.test.ts — blocks from CalendarFixture.week()
it("a finished block keeps its height", () => { expect(CalendarLive.height(tueSprint, AS_OF, AS_OF + 3_600_000)).toBe(90); });
it("the running block grows from its visible part up to the window end", () => {
  const small = { ...wedLive, height: 30, live: { visible_minutes: 10, limit_minutes: 648 } };
  expect(CalendarLive.height(small, AS_OF, AS_OF + 5 * 60_000)).toBe(30);
  expect(CalendarLive.height(small, AS_OF, AS_OF + 25 * 60_000)).toBe(35);
  expect(CalendarLive.height(wedLive, AS_OF, AS_OF + 1000 * 60_000)).toBe(648);
  expect(CalendarLive.height(wedLive, AS_OF, AS_OF - 60_000)).toBe(60);
});
it("day totals add the running minutes only on the running day", () => {
  expect(CalendarLive.dayTotal(tue, AS_OF + 3_600_000)).toBe("2:30");
  expect(CalendarLive.dayTotal(wed, AS_OF + 29.5 * 60_000)).toBe("1:30"); // 60 + 29.5 -> 90 half up
});
// CalendarLayout.test.ts
it("minutes to pixels at 40px per hour", () => {
  expect(CalendarLayout.px(90)).toBe(60); expect(CalendarLayout.gridHeight(780)).toBe(520);
});
it("styles a block in its column", () => {
  expect(CalendarLayout.blockStyle(tueEntry4, 60)).toBe("top: 120px; height: 38px; left: calc(50% + 3px); width: calc(50% - 6px)");
  expect(CalendarLayout.blockStyle({ ...tueSprint, column: 0, columns: 1 }, 90)).toBe("top: 80px; height: 58px; left: calc(0% + 3px); width: calc(100% - 6px)");
});
it("a 30-minute minimum block is drawn 18px tall", () => {
  expect(CalendarLayout.blockStyle({ ...tueSprint, top: 750, height: 30 }, 30)).toContain("height: 18px");
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the constants and the three classes; switch `WeekTotal.live` to `LiveMinutes.since`.
- [ ] **Step 4: Run the four files again, one at a time.** Expected: PASS (`WeekTotal.test.ts` unchanged).
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): live growth and pixel layout for calendar blocks"`

---

### Task 7: Add mode for the entry editor, and reloading views after changes

**Files:**
- Create: `ui/src/stores/ViewReloader.ts`, `ui/src/types/reload.ts`
- Modify: `ui/src/stores/TrackerStore.ts`, `ui/src/stores/CatalogSync.ts`, `ui/src/services/EntryForm.ts`, `ui/src/screens/tracker/EntryEditor.svelte`
- Test: `ui/src/stores/__tests__/{TrackerStore,CatalogSync,ViewReloader}.test.ts`, `ui/src/services/__tests__/EntryForm.test.ts`, `ui/src/screens/tracker/__tests__/EntryDialog.test.ts` (rerun), `ui/src/screens/tracker/__tests__/TrackerScreen.test.ts` (rerun), `ui/src/screens/reports/__tests__/ReportsScreen.test.ts` (rerun)

**Interfaces:**
- Produces:
  - `types/reload.ts`: `export interface Reloadable { reload(): Promise<void> }`.
  - `ViewReloader(views: Reloadable[])`; `reload(): void` calls every `view.reload()` without awaiting (each store reports its own errors).
  - `CatalogSync(catalog, tracker, onchange: () => void = () => {})`; `refresh()` calls `onchange()` after both loads.
  - `TrackerStore`:
    - `adding: Readable<EntryFormState | null>`; `openAdd(form: EntryFormState): void` (clears `editing`); `openEdit` clears `adding`; `closeEdit()` clears both;
    - `onchange` now also fires after a successful `start`, `stop`, `discard`, `continueEntry` and `addManual` (it already fires after `saveEdit`, `deleteEntry` and the Undo restore). `editDraft` (typing in the running entry) does not fire it.
  - `EntryForm.forSlot(date: string, slot: HourSlotView, draft: EntryFields, projects: ProjectView[]): EntryFormState` = `blank(date, slot.from, slot.to, draft.project_id, billableFor(project of draft, draft.billable))` — the mockup's `openNew` (the tracker's current project), with the app's existing billable rule.
  - `EntryEditor.svelte`: after the `$editing` branch, `{:else if $adding}` renders `EntryDialog` with `entry={null}`, `initial={$adding}`, `onsave` → `tracker.saveEdit(null, fields, span, spanChanged)`, `ondelete` a no-op (the dialog hides Delete without an entry), `onclose` → `tracker.closeEdit()`.

- [ ] **Step 1: Write the failing tests.**

```ts
// TrackerStore.test.ts
it("openAdd and closeEdit drive the add dialog state", () => {
  const form = EntryForm.blank("2026-12-08", "09:00", "10:00", null, true);
  store.openAdd(form); expect(get(store.adding)).toEqual(form);
  store.openEdit(FakeTrackerApi.view()); expect(get(store.adding)).toBeNull();
  store.openAdd(form); store.closeEdit(); expect(get(store.adding)).toBeNull(); expect(get(store.editing)).toBeNull();
});
it("saving an added entry creates it and fires onchange", async () => {
  store.openAdd(form); await store.saveEdit(null, EntryForm.fields(form), EntryForm.span(form), true);
  expect(api.createEntry).toHaveBeenCalledWith(EntryForm.fields(form), { date: "2026-12-08", from: "09:00", to: "10:00" });
  expect(onchange).toHaveBeenCalledTimes(1); expect(get(store.adding)).toBeNull();
});
it.each(["start", "stop", "discard", "addManual"] as const)("fires onchange after %s", async (action) => {
  // running state arranged so the action succeeds (start: none running; stop/discard: running)
  await store[action](); expect(onchange).toHaveBeenCalledTimes(1);
});
it("fires onchange after continueEntry, not while typing in the running entry", async () => {
  await store.continueEntry(FakeTrackerApi.view()); expect(onchange).toHaveBeenCalledTimes(1);
  await store.setDescription("typing"); expect(onchange).toHaveBeenCalledTimes(1);
});
// CatalogSync.test.ts
it("calls onchange after reloading", async () => { /* new CatalogSync(catalog, tracker, onchange).refresh() -> onchange called once, after both loads resolved */ });
// ViewReloader.test.ts
it("reloads every view", () => { /* two { reload: vi.fn().mockResolvedValue(undefined) } -> both called once */ });
// EntryForm.test.ts
it("forSlot prefills the day, the hour and the tracker's project", () => {
  const draft = { description: "x", project_id: 2, tag_ids: [1], billable: true };
  const projects = [FakeCatalogApi.project({ id: 2, billable_default: false })];
  expect(EntryForm.forSlot("2026-12-08", { from: "09:00", to: "10:00" }, draft, projects)).toEqual(
    { description: "", projectId: 2, tagIds: [], billable: false, date: "2026-12-08", from: "09:00", to: "10:00" });
  expect(EntryForm.forSlot("2026-12-08", { from: "19:00", to: "20:00" }, { ...draft, project_id: null }, projects).billable).toBe(true);
});
```

  (Use the project builder `FakeCatalogApi` already has, or the `ProjectView` literal shape `EntryForm.test.ts` uses.)
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the type, `ViewReloader`, the `CatalogSync` argument, the `TrackerStore` changes, `EntryForm.forSlot` and the `EntryEditor` branch.
- [ ] **Step 4: Run every listed file again, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): add mode for the entry editor; reload views after entry changes"`

---

### Task 8: Calendar screen components

**Files:**
- Create: `ui/src/screens/calendar/{CalendarScreen,CalendarHeader,HourGutter,DayColumn,CalendarBlock}.svelte`
- Modify: `ui/src/styles/controls.css` (`.btn.step { width: 40px; padding: 0; justify-content: center; }`), `ui/src/screens/reports/ReportsHeader.svelte` (drop its `.right :global(.step)` rule)
- Test: `ui/src/screens/calendar/__tests__/CalendarScreen.test.ts` (new), `ui/src/screens/reports/__tests__/ReportsHeader.test.ts` (rerun)

**Interfaces:**
- Consumes: Tasks 5–7; `Button`, `Icon` (`prev`, `next`), `Card`, `EntryEditor`, `Ticker`.
- Produces:
  - **`CalendarHeader.svelte`** `{ label: string; onshift: (direction: ShiftDirection) => void; onthisweek: () => void }`: `h1.h` 24px `Calendar`; right group gap 8px: step `Button` `Previous week` (Icon `prev`), `Button` with the label text and title `This week`, step `Button` `Next week` (Icon `next`).
  - **`HourGutter.svelte`** `{ hours: HourSlotView[] }`: 52px wide, `padding-top: 34px`, one 40px mono 11px muted row per `hour.from`.
  - **`CalendarBlock.svelte`** `{ block: CalendarBlockView; style: string; onopen: (block: CalendarBlockView) => void }`: absolute `<button>` with the Global Constraints look, `style` + `background: {color}33; border-left-color: {color}`, classes `cut-top`/`cut-bottom`/`live`, label and sub spans.
  - **`DayColumn.svelte`** `{ day: CalendarDayView; hours: HourSlotView[]; windowMinutes: number; asOfMs: number; nowMs: number; onadd: (day: CalendarDayView, slot: HourSlotView) => void; onopen: (block: CalendarBlockView) => void }`: `flex: 1; min-width: 0; border-left: 1px solid var(--line)`; 34px header (`day.label` in `var(--accent)` with class `today` or `var(--muted)`, then the mono total from `CalendarLive.dayTotal`); a `position: relative` body of `CalendarLayout.gridHeight(windowMinutes)` px with one 40px `.slot` button per hour (border-top `var(--line)`, hover `var(--raise)`, aria `CALENDAR_TEXT.slotAria(day.long_label, slot.from)`), then the blocks styled by `CalendarLayout.blockStyle(block, CalendarLive.height(block, asOfMs, nowMs))`.
  - **`CalendarScreen.svelte`** `{ calendar: CalendarStore; tracker: TrackerStore; catalog: CatalogStore; ticker: Ticker; onopentracker: () => void }`:
    - `onMount` → `calendar.load()`;
    - `CalendarHeader` (label `$view?.label ?? ""`, `onshift` → `calendar.shift`, `onthisweek` → `calendar.thisWeek`), the hint paragraph (13px muted), then once `$view` is set a `Card` (`overflow-x: auto; padding: 12px 12px 16px`) holding a flex row `min-width: 780px` of `HourGutter` and seven `DayColumn`s (`nowMs = $now` from `ticker.now`), and `EntryEditor`;
    - `onadd(day, slot)` → `tracker.openAdd(EntryForm.forSlot(day.date, slot, get(tracker.draft), get(catalog.projects)))`;
    - `onopen(block)` → `block.live ? onopentracker() : tracker.openEdit(block.entry)`.

- [ ] **Step 1: Write the failing tests** (`FakeCalendarApi`, `FakeTrackerApi`, `FakeCatalogApi`; `TrackerStore` built with `onchange = () => void calendar.reload()`; `ticker = { now: writable(CalendarFixture.AS_OF) }`; `onopentracker = vi.fn()`).

```ts
it("draws the week: header, hours, days, today and totals", async () => {
  const { findByRole, getByRole, getAllByText, getByText } = renderScreen();
  expect(await findByRole("button", { name: "Dec 7 – Dec 13, 2026" })).toBeInTheDocument();
  expect(getByRole("heading", { name: "Calendar" })).toBeInTheDocument();
  expect(getByText("07:00")).toBeInTheDocument(); expect(getByText("19:00")).toBeInTheDocument();
  expect(getByText("Wed 9")).toHaveClass("today"); expect(getByText("Tue 8")).not.toHaveClass("today");
  expect(getByText("2:30")).toBeInTheDocument();
  expect(getByRole("button", { name: /Sprint/ })).toHaveAttribute("style", expect.stringContaining("left: calc(0% + 3px); width: calc(50% - 6px)"));
});
it("‹ › and the week label move between weeks", async () => {
  await user.click(await findByRole("button", { name: "Previous week" })); expect(calendarApi.week).toHaveBeenLastCalledWith(-1);
  await user.click(getByRole("button", { name: "Next week" })); await user.click(getByRole("button", { name: "Next week" }));
  expect(calendarApi.week).toHaveBeenLastCalledWith(1);
  await user.click(getByRole("button", { name: "Dec 7 – Dec 13, 2026" })); expect(calendarApi.week).toHaveBeenLastCalledWith(0);
});
it("an empty hour opens Add time for that day and hour, and saving reloads the week", async () => {
  await user.click(await findByRole("button", { name: "Add time on Tue, Dec 8 at 09:00" }));
  expect(getByRole("dialog", { name: "Add time" })).toBeInTheDocument();
  expect(getByLabelText("From")).toHaveValue("09:00"); expect(getByLabelText("To")).toHaveValue("10:00");
  expect(queryByRole("button", { name: "Delete" })).toBeNull();
  await user.click(getByRole("button", { name: "Save" }));
  expect(trackerApi.createEntry).toHaveBeenCalledWith(expect.anything(), { date: "2026-12-08", from: "09:00", to: "10:00" });
  expect(calendarApi.week).toHaveBeenCalledTimes(2);
});
it("a block opens Edit; the running block goes to the tracker", async () => {
  await user.click(await findByRole("button", { name: /Sprint/ }));
  expect(getByRole("dialog", { name: "Edit time entry" })).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Close" }));   // or Escape, as EntryDialog.test.ts does
  await user.click(getByRole("button", { name: /running · 09:12–now/ }));
  expect(onopentracker).toHaveBeenCalled(); expect(queryByRole("dialog")).toBeNull();
});
it("the running block and its day total tick with the clock", async () => {
  const running = await findByRole("button", { name: /running/ });
  expect(running).toHaveAttribute("style", expect.stringContaining("height: 38px"));   // 60 min
  ticker.now.set(CalendarFixture.AS_OF + 30 * 60_000);
  await tick();
  expect(running).toHaveAttribute("style", expect.stringContaining("height: 58px"));   // 90 min
  expect(getByText("1:30")).toBeInTheDocument();
});
```

  (Adapt the dialog's accessible name and the close control to the ones `EntryDialog.test.ts` already uses.)
- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/screens/calendar/__tests__/CalendarScreen.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** the five components and move the `.step` rule to `controls.css`.
- [ ] **Step 4: Run it again, then `ReportsHeader.test.ts`, one at a time.** Expected: PASS. Then `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): Calendar week screen"`

---

### Task 9: AppShell and App wiring

**Files:**
- Modify: `ui/src/layout/AppShell.svelte` (+ `calendar: Snippet`; the `{:else}` placeholder branch goes), `ui/src/layout/__tests__/AppShellHarness.svelte`, `ui/src/App.svelte`, `ui/src/constants/nav.ts` (drop `PLACEHOLDER_TEXT`)
- Delete: `ui/src/screens/PlaceholderScreen.svelte`
- Test: `ui/src/layout/__tests__/AppShell.test.ts`, `ui/src/__tests__/App.test.ts`

**Interfaces:**
- Consumes: Tasks 5, 7, 8.
- Produces:
  - `AppShell` renders `calendar()` for `"calendar"`; with all five screens built the branch chain ends at `settings` (no placeholder).
  - `App.svelte`: `const calendarStore = new CalendarStore(new CalendarWeekService(), toasts)`; `const views = new ViewReloader([reportsStore, calendarStore])` created before `TrackerStore`; `TrackerStore`'s `onchange` = `() => views.reload()`; `new CatalogSync(catalog, trackerStore, () => views.reload())`; `MonthOverrideStore`'s callback unchanged; snippet `calendar` → `<CalendarScreen calendar={calendarStore} tracker={trackerStore} {catalog} {ticker} onopentracker={() => nav.screen.set("tracker")} />`. Keep plan 5's `onexport` wiring as merged.

- [ ] **Step 1: Write the failing tests.**

```ts
// AppShell.test.ts — replace the three placeholder assertions
it("renders the calendar snippet on Calendar", async () => {
  await user.click(getByRole("button", { name: "Calendar" }));
  expect(getByText("Calendar body")).toBeInTheDocument();
});
// App.test.ts — reply calendar_week: CalendarFixture.week(); create_entry: FakeTrackerApi.view()
it("opens Calendar, adds time from an empty hour and reloads the week", async () => {
  const view = render(App);
  await user.click(view.getByRole("button", { name: "Calendar" }));
  await user.click(await view.findByRole("button", { name: "Add time on Tue, Dec 8 at 09:00" }));
  await user.click(view.getByRole("button", { name: "Save" }));
  expect(commands.filter((c) => c === "calendar_week")).toHaveLength(2);
  expect(payloads[commands.lastIndexOf("create_entry")]).toMatchObject({ span: { date: "2026-12-08", from: "09:00", to: "10:00" } });
});
it("the running block takes you to the tracker", async () => {
  // Calendar -> click /running/ -> heading of the tracker screen is shown
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the snippet, the wiring, and delete the placeholder and its constant (`grep -rn "PlaceholderScreen\|PLACEHOLDER_TEXT" ui/src` must print nothing).
- [ ] **Step 4: Run both files again, one at a time.** Expected: PASS. Then `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): wire the Calendar screen into the app"`

---

### Task 10: Mock backend for Calendar

**Files:**
- Create: `ui/src/dev/MockBlockLayout.ts`, `ui/src/dev/MockCalendarWeek.ts`
- Modify: `ui/src/dev/MockBackend.ts`, `ui/src/constants/mock.ts`
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- Consumes: `MockDb`, `MockViews.entry`, `MockCalendar.mondayOf`, `MockPeriods.label`, `DateText`, `DurationText`, `TimeText.clock`.
- Produces:
  - Constants in `constants/mock.ts`: `MOCK_CALENDAR = { firstHour: 7, endHour: 20, minBlockMinutes: 30, runningPrefix: "running · ", runningEnd: "now", timeSeparator: "–" }`.
  - `MockBlockLayout` (class comment: "sanctioned Rust-authoritative duplicate (ruling F12)" of `CalendarWindow` + `ColumnLayout`): `static span(dayStartMs: number, startMs: number, endMs: number): { top; height; visible; cut_top; cut_bottom }` using local `Date` wall-clock minutes; `static columns(extents: [number, number][]): { column: number; columns: number }[]`.
  - `MockCalendarWeek(db, views, now)` (same class comment, mirror of `CalendarService` + `CalendarWeekMapper`): `week(offset: number): CalendarWeekView`.
  - `MockBackend` handler `[COMMANDS.calendarWeek]: (a) => calendar.week(a.offset as number)`.

- [ ] **Step 1: Write the failing test.**

```ts
it("serves a calendar week with the running block and no hidden overlaps", () => {
  const backend = new MockBackend(() => NOW);
  const week = backend.handle("calendar_week", { offset: 0 }) as CalendarWeekView;
  expect(week.days).toHaveLength(7); expect(week.days[0].label).toMatch(/^Mon \d+$/);
  expect(week.days.filter((d) => d.today)).toHaveLength(1);
  const blocks = week.days.flatMap((d) => d.blocks);
  expect(blocks.filter((b) => b.live !== null)).toHaveLength(1);           // the seed's running entry
  for (const day of week.days)
    for (const a of day.blocks) for (const b of day.blocks)
      if (a !== b && a.top < b.top + b.height && b.top < a.top + a.height) expect(a.column).not.toBe(b.column);
  const before = backend.handle("calendar_week", { offset: -1 }) as CalendarWeekView;
  expect(before.label).not.toBe(week.label); expect(before.days.flatMap((d) => d.blocks).every((b) => b.live === null)).toBe(true);
});
```

  The existing "handles every command in COMMANDS" test must pass with the new command.
- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/dev/__tests__/MockBackend.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** the constants, the two classes and the handler.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(dev): calendar week in the mock backend"`

---

### Task 11: Visual check against the mockup and final checks

**Files:**
- Modify: only what the visual check shows is off (styles, spacing, copy) in Task 8 files.
- Create: screenshots in `.superpowers/sdd/2026-12-13-tallyhour-06-calendar/` (create the folder first).

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|MockCalendarWeek" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900, dark theme, and go to Calendar. Open `docs/mockup/app.dc.html` in a second page and go to its Calendar.
  3. Compare:
     - header: 24px h1, ‹ label › buttons (40px steps), the hint line;
     - grid card: gutter 52px with 13 mono 11px labels aligned to the hour lines, 34px day headers with today in accent and mono totals, 40px hour rows with line borders and hover `var(--raise)`, 520px body;
     - blocks: `{color}33` fill, 3px left border, 6px radius, 11px label with ellipsis and mono muted sub, 3px insets, 18px minimum; the running block's `running · HH:MM–now` and its growth over a minute;
     - overlaps: add an entry over an existing one from an empty hour (adjust its times in the dialog) — both blocks half width, side by side;
     - edges: add an entry 05:00–06:30 and one 22:00–01:30 — each sits at its edge with a dashed cut edge;
     - dialogs: Add time prefilled with the clicked day and hour; Edit from a block; the running block switches to the tracker;
     - ‹ › to last and next week and the label back to this week; horizontal scroll at a 900px window.
  4. Fix deviations and re-run the affected component tests, one file at a time.
  5. Save: `calendar-week-dark.png`, `calendar-add-dark.png` (dialog prefilled), `calendar-edit-dark.png`, `calendar-overlap-dark.png`, `calendar-edges-dark.png`, `calendar-last-week-dark.png`, `calendar-narrow-dark.png` (900px), `calendar-week-light.png` (theme toggled).
  6. `list_network_requests`: nothing leaves `localhost`.
  7. Stop the dev server.
- [ ] **Step 3: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 4: Commit** the visual fixes, if any: `git add -A && git commit -m "fix(ui): Calendar visual fixes"`. `.superpowers/sdd/` is git-ignored, so the screenshots stay local.

---

## Self-review

1. **Spec coverage:**
   - Goal "calendar week view for seeing and adding entries": seeing — Tasks 1–4, 8; adding from an empty hour — Tasks 7, 8, 9; editing from a block — Tasks 7, 8.
   - Spec 6.6 Calendar screen and the shared Add/Edit dialog: Tasks 7–9 (one `EntryEditor`, now with Add mode, reused by Tracker, Reports and Calendar).
   - Spec 7.1 UTC storage, local days, start-date rule including midnight crossers: Tasks 3, 4 (zone and DST tests in Task 3).
   - Spec 6.5 the UI ticks from the start time, nothing saved per second: Tasks 1, 6, 8 (growth from `as_of`, no writes).
   - Mockup details (07:00–20:00, 40px/h, labels, colors, running sub, slot prefill, running block → tracker): Global Constraints, Tasks 1, 3, 6, 8, 11.
   - Spec 11 tests one file at a time: every run step.
2. **Step scan:** each code step names its file and signature; the clipping and column rules are fixed in Global Constraints; test values are computed (09:00 → top 120; 09:12–10:12 → 132/60, limit 780−132 = 648; 60 min → 40px − 2 = 38px; 90 min → 58px; Monday 2:00 + 0:45 = 2:45; DST 60 + 60 real minutes = 2:00).
3. **Type consistency:** `CalendarWeekView`/`CalendarDayView`/`CalendarBlockView`/`HourSlotView`/`LiveGrowth` (Task 1) are what Tasks 3–10 use; `BlockSpan` and `ColumnSlot` stay internal; `CalendarStore.{view, offset, load, reload, shift, thisWeek}` (Task 5) are what Tasks 8–9 call; `Reloadable.reload` matches `ReportsStore.reload` and `CalendarStore.reload`; `EntryForm.forSlot` takes `HourSlotView` (Task 7) as `DayColumn` passes it (Task 8); `ShiftDirection` is the existing `types/reports.ts` type.
4. **Review Focus:** item 1 → Tasks 1, 3; item 2 → Tasks 2, 3, 8; item 3 → Task 3; item 4 → Tasks 6, 7, 8; item 5 → Task 5.
5. **Proportion:** bodies are left to the implementer; code blocks are test assertions, the view types and one interface list.
