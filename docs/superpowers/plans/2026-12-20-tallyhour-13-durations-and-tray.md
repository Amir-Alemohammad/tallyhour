# Readable Durations and Tray Icon Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Durations in the PDF and its preview read as hours and minutes (`34h 00m`), not clock time, and the tray icon becomes a smooth version of the app's tally-mark logo.

**Architecture:** `tallyhour-core` gains one hours-and-minutes formatter. The export crate's `CellText::printed` (PDF and preview only) and the overtime label use it; `display`/`plain` (Excel, CSV, text previews) keep `h:mm`. The tray glyph is redrawn as the logo's three vertical strokes plus the diagonal, anti-aliased by supersampling.

**Tech Stack:** Rust (tallyhour-core, tallyhour-export, src-tauri), Svelte preview fed by the Rust mapper.

**Spec:** user requests of 2026-12-20, recorded here (no separate spec): "It's like clock time, improve it to know is hours and minutes" — chose option 2, every duration in the PDF and preview; "improve the tray icon to have better looking". Controller calls: format `34h 00m`; the tray shows the app logo's tally marks.

## Global Constraints

- Duration text in the PDF and the Export preview: `{h}h {mm}m` — hours without padding, minutes always two digits: `0h 00m`, `5h 45m`, `145h 00m`, `203h 53m`. Signed: `+54h 14m`, `−2h 50m` (U+2212, which the PDF prints as `-` via the existing stand-in), and a zero difference reads as today (no sign change).
- Applies to: Hours rows (required, worked, extra/missing), the overtime label `Overtime pay (54h 14m × 1×)` (this label is model text and so reads the same in every format), project hours and totals, weekly chart values and total, Detailed entry durations and totals, Summary/Weekly totals.
- Unchanged: clock times (Detailed start/end `09:00`), Excel cells, CSV values, JSON, the Excel/CSV text preview, the app's own screens.
- Tray glyph: the app icon's marks from `src-tauri/icons/app-icon.svg` (vertical strokes at x = 315, 512, 709 from y = 276 to 748; diagonal from (236, 630) to (788, 394); stroke width 87; round caps; on a 1024 viewBox) scaled to the glyph so the marks fill the square with a small margin, no background, one colour (white on Linux, black template on macOS, as today), anti-aliased: alpha = covered share of 4×4 sub-samples per pixel.
- Clean code (hard): constants in `constants/`, types in `types/`, one responsibility per file, helpers in classes/private methods, no free helper functions in test files.
- Tests one file at a time, `--test-threads=1`; vitest one file, judged by exit code. `free -m` before builds; `CARGO_BUILD_JOBS=2`. Never `pnpm tauri dev` (the user runs one).

## Review Focus

1. Zero minutes and exact hours: `0h 00m`, `145h 00m`. Test in Task 1.
2. Large totals (1000+ hours) and negative differences: `1203h 05m`, `−2h 50m` / PDF `-2h 50m`. Tests in Task 1.
3. Right-aligned columns still end at the margin with the wider text. Existing PDF tests in Task 1.
4. The tray glyph is symmetric where the logo is, has partial-alpha edge pixels, fully transparent corners. Test in Task 2.

---

### Task 1: Hours-and-minutes durations in the PDF and preview

**Files:**
- Modify: `crates/tallyhour-core/src/duration.rs` (or a new formatter file per the crate's pattern), `crates/tallyhour-core/src/pay_difference.rs`, core constants, `crates/tallyhour-export/src/cell_text.rs`, `crates/tallyhour-export/src/document/pay_section.rs`, any chart text that formats minutes outside `CellText`
- Test: `crates/tallyhour-core/tests/` (duration tests), `crates/tallyhour-export/tests/document.rs`, `tests/pdf_layout.rs`, `src-tauri/tests/export_service.rs`, the UI preview test fixtures only if they assert formatted text from Rust

**Interfaces:**
- Produces: `DurationFormat::hours_minutes(minutes: i64) -> String` (`34h 00m`); `PayDifference::signed_hours_minutes(&self) -> String` (`+54h 14m` / `−2h 50m`); `NumberText::hours_minutes_rounded(minutes: Decimal) -> String` for the overtime label; `CellText::printed` formats `Cell::Minutes` and `Cell::SignedMinutes` with these, while `display` and `plain` keep `h:mm`.

- [ ] **Step 1: Tests**: core: `hours_minutes(0) == "0h 00m"`, `(345) == "5h 45m"`, `(8700) == "145h 00m"`, `(72185) == "1203h 05m"`; signed `+54h 14m`, `−2h 50m`; rounded overtime `414.2857` min → `6h 54m`. Export: `CellText::printed` for Minutes/SignedMinutes gives the new text, `display`/`plain` unchanged; Salary PDF shows `145h 00m`, `+5h 45m`, `Overtime pay (5h 45m × 1×)`, project hours `82h 10m`, and the weekly chart value `82h 10m`; CSV output unchanged except the overtime label. Preview (export_service): Hours rows and chart values use the new text.
- [ ] **Step 2: Run each file alone; expect failures.**
- [ ] **Step 3: Implement.** Update existing expectations that legitimately change.
- [ ] **Step 4: Run every export test file, the core duration/number tests, `export_service`, and the reports UI tests alone; clippy; fmt; `pnpm lint`. Render a Salary and a Weekly PDF page 1 (temporary, uncommitted) to `/tmp/claude-1000/s/270574681549/scratchpad/samples5/` and look at them.**
- [ ] **Step 5: Commit** `feat(export): durations read as hours and minutes in the PDF`

### Task 2: Tally-mark tray icon

**Files:**
- Modify: the `TrayGlyph` file in `src-tauri/src/platform/`, `src-tauri/src/constants/` tray glyph constants (remove the clock ones)
- Test: `src-tauri/tests/tray_glyph.rs`

**Interfaces:**
- Keeps: `TrayGlyph::rgba(size: u32, rgb: [u8; 3]) -> Vec<u8>` and `TrayGlyph::platform_rgb()`; callers unchanged.

- [ ] **Step 1: Tests** (replace the clock tests): at 32 px — the four corners are fully transparent; the three vertical strokes are present (opaque pixels at the scaled x of each stroke, mid-height); the diagonal is present (opaque pixel at its scaled midpoint); some pixels have 0 < alpha < 255 (anti-aliased); every opaque or partial pixel carries the given rgb; the glyph is the same at 16 and 22 px in shape (strokes present).
- [ ] **Step 2: Run alone; expect failure.**
- [ ] **Step 3: Implement** with a capsule (segment with round caps) distance test per sub-sample; marks scaled from the 1024 viewBox to fill the glyph with a 1-px margin.
- [ ] **Step 4: Run `tray_glyph` alone; clippy; fmt. Write the 32 px glyph to `/tmp/claude-1000/s/270574681549/scratchpad/tray-glyph.png` (temporary, uncommitted) on a dark background and look at it at 1× and 4×.**
- [ ] **Step 5: Commit** `feat(tray): the tray icon is the app's tally mark`

### Task 3: Seconds in the tracker list, like Clockify

User request (2026-12-20): "show the seconds like the clockify" — on the Time tracker screen, entry durations and day totals read `4:04` today; they should read `4:04:12` (H:MM:SS, hours unpadded), as Clockify does.

**Scope (controller calls):** the Time tracker screen only: each entry's duration (`EntryView.duration_label`, `src-tauri/src/views/entry_view_mapper.rs`), each day's total (`DayGroupView.total_label`, `src-tauri/src/views/recent_builder.rs`) and the header's "This week" total (`EntryService::week_total`, its view and `TrackerScreen.svelte`). Seconds come from the entries' start/end milliseconds; totals sum seconds, not rounded minutes. Reports, calendar, exports and the rounding setting are unchanged. A running entry keeps its live `0:00:00` timer.

**Interfaces:** core gains `DurationFormat::hms_from_seconds(seconds: i64) -> String` (or reuse `DurationFormat::hms(ms)` if it already gives `H:MM:SS`); entry and day views carry the seconds-based label; field names may stay.

- [ ] Tests first (core formatter: `0:00:00`, `4:04:12`, `38:14:05`; mapper: an entry 10:27:00–14:31:12 labels `4:04:12`; a day of two such entries totals by seconds; week total label in `H:MM:SS`; UI tests that assert the old labels updated).
- [ ] Implement; run the touched test files one at a time; clippy; fmt; lint; types:check if types change.
- [ ] Commit `feat(tracker): durations show seconds, like Clockify`.

### Task 4: The tray glyph matches the new clock icon

User request (2026-12-20): the app icon became a white clock on an indigo tile (`src-tauri/icons/app-icon.svg`). Ruling R3: the tray glyph follows it — the same clock ring (centre 512, radius 290, stroke 64 on the 1024 viewBox) and two round-capped hands (512,330 → 512,512 → 396,590), no tile, one colour (white on Linux, black template on macOS), anti-aliased with 4×4 supersampling, scaled to fill the glyph with a 1 px margin. Keep `TrayGlyph::rgba` / `platform_rgb`. Tests: transparent corners and centre-of-ring gaps, ring present at the four compass points, both hands present, partial-alpha edge pixels, shape present at 16, 22 and 32 px. Commit `feat(tray): the tray icon is the app's clock`.

### Task 5: Hover and focus states, and tooltips on icon-only buttons

User request (2026-12-20): "Add hover for everywhere which you think is needed for the different elements."

- Audit every interactive element in `ui/src` (buttons, icon buttons, segmented controls, chips, list rows that open or continue an entry, menu and picker rows, links, checkboxes and toggles, calendar blocks, table rows that act on click, dialog close buttons, the sidebar navigation and theme toggle).
- Each one gets: a hover state (a subtle background or colour change using the theme tokens `--raise`, `--soft`, `--line`, `--accent`, never a new hard-coded colour), `cursor: pointer`, a `:focus-visible` ring that matches it, and a disabled state with no hover effect. Primary buttons darken or lighten slightly; destructive buttons (delete, discard, stop) use `--danger`. Transitions are short (about 120 ms) and turned off under `prefers-reduced-motion`.
- Shared rules live in the global styles (`ui/src/styles/controls.css`, `base.css`) where a class already exists; component-only styles stay in the component. No duplicated hover blocks: reuse a shared class where several components have the same kind of control.
- Every icon-only button gets a tooltip with the same text as its `aria-label` (a `title`, or the app's existing tooltip pattern if there is one).
- Both themes must work: check light and dark.
- Tests: where components have tests, add assertions that icon-only buttons expose the tooltip text; CSS hover itself is checked visually: render the main screens in the dev mock (`pnpm vite:mock --port 1431 --strictPort`) in headless Chrome with hover forced (DevTools `:hover` emulation, or screenshots while hovering) and look at them. Stop that vite process afterwards.
- Commit `feat(ui): hover and focus states everywhere, tooltips on icon buttons`.
