# Tallyhour Plan 8: Clockify Import, Backup and Restore — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn on the Settings Data card. Import a Clockify "Detailed report" CSV through a dry-run preview that is committed in one transaction. Save the whole database as versioned JSON through the save dialog. Restore such a file after a summary and a confirm, taking a safety copy of the database file first.

**Architecture:**
- **Parsing and planning are pure, in `tallyhour-core/src/clockify/`.** The pipeline has four steps:
  1. `ClockifyTable::read` turns bytes into trimmed records.
  2. `DateOrderDetector::detect` finds the date order, or says the file is ambiguous.
  3. `ClockifyRows::read` turns each record into UTC times in a `LocalZone`, or a skip reason.
  4. `ImportPlanner::plan` matches projects and tags against the catalog and drops duplicates.
  The result is an `ImportPlan`. The store writes it with `ImportRepo::apply` in one transaction.
- **Backup and restore live in `tallyhour-store/src/backup/`.**
  - `BackupReader` dumps every table into a `BackupDocument`. `BackupJson` writes and parses it, checking versions first.
  - `Restorer::replace_all` deletes and re-inserts every table in one transaction on the live connection.
  - `SafetyCopy` runs `VACUUM INTO` on a timestamped file beside the database.
- **Every file goes through a dialog opened from Rust.** The plan-5 `SavePicker` and a new `OpenPicker` are the only ways in. A picked file is read in Rust (size capped) and kept in `PendingFiles` between the preview and the commit. The webview never gets a path to read or bytes to send. The capability file stays `core:default`.
- **The commit plans again under the same database lock.** A project or entry added between preview and commit is still matched or counted as a duplicate.
- **Rust keeps no cached data.** `AppState` is the connection, and plan 7's tray loop reads the database every second. So after a restore, only the UI reloads its stores, through a new `DataSync`.
- The UI gets two thin services, `ImportStore`, `BackupStore`, `DataSync`, an enabled `DataCard`, an `ImportDialog`, a `RestoreDialog`, and dev-mock support.

**Tech Stack:** as plans 2–7 (Rust 1.98.1, Tauri 2.13.1, rusqlite 0.44.0 bundled, ts-rs 12, chrono 0.4.46, Svelte 5.61 runes, Vite 8, Vitest 5 + Testing Library). **No new dependencies and no new pins:**
- `tallyhour-core` gains `csv = { workspace = true }`. That is `=1.4.0`, already pinned and used by `tallyhour-export`.
- `tallyhour-store` gains `serde = { workspace = true }`.
- `Cargo.lock` gains no new crate.
- `VACUUM INTO` needs SQLite 3.27 or later. The bundled SQLite is far newer, so no `backup` feature is needed.
- `tauri-plugin-dialog =2.9.0` already has `blocking_pick_file`.

**Spec:** `docs/superpowers/specs/2026-12-13-tallyhour-design.md`, sections:
- 2: the goal "Optional import of Clockify data (CSV)", and the non-goal "Clients … The Clockify import ignores its Client column".
- 3: offline, one SQLite file, and its location.
- 6.1: `clockify` is a core module.
- 6.2: all writes are transactional.
- 7.1: UTC storage, local days.
- 7.5: "Data: database path (read only), Clockify import, JSON backup, JSON restore".
- 10: import, backup and restore. This is the binding section.
- 11: the Clockify parser is unit-tested.
- 17: "JSON restore is added next to backup, with a safety copy taken first", and "The Clockify importer detects the date and time format and asks only when the file is ambiguous".

Visual source:
- `docs/mockup/app.dc.html`: the Data card (lines 364–373) and `importClockify` (lines 754–790), for the toast copy and the new-project rule.
- The mockup has no import preview and no restore dialog. Both follow the app's own `Dialog` with the `ProjectDialog` button row.

**Plan series:** plan 8 of 9. Starts from `main` after plans 6 (Calendar) and 7 (Tray, idle, reminders) are merged. It uses:
- from plan 6: `ViewReloader.reload()`, and `CatalogSync(catalog, tracker, onchange)` whose `onchange` is `() => views.reload()` in `App.svelte`;
- from plan 7: the `SettingsScreen` `onpreviewidle` prop, `Ipc::open` managing `IdleInbox`, the `AppBuilder` tray and runner wiring, the `command_registry` idle and quit commands, and the `MockBackend`/`installMock` event changes. Keep all of them when this plan edits those files.
- Plan 7's tray loop reads the database each tick, so a restore or import reaches the tray with no hook.

Out of scope: packaging and the README (plan 9).

## Decisions (spec readings, recorded for the owner)

- **D1. The parser goes in core, not in a new crate.**
  - Spec 6.1 names `clockify` as a `tallyhour-core` module.
  - The parser is pure over `&[u8]`, so core's "no I/O" rule holds. The only dependency it adds is the workspace's `csv`.
  - Rejected: a new `tallyhour-clockify` crate. It would add a manifest and a crate boundary to a few hundred lines that need core's `LocalZone`, `Project` and `Tag` anyway.
- **D2. A backup is versioned JSON through the save dialog (spec 10), not a SQLite file.**
  - `VACUUM INTO` is used only for the safety copy, which the spec calls "a safety copy of the current database file".
  - There is **no automatic schedule and no retention**: spec 10 and 7.5 name only the manual backup.
  - Safety copies are never pruned. Each restore makes one, and the toast names it.
  - Default name: `tallyhour-backup-YYYY-MM-DD.json` (mockup).
- **D3. A restore is one transaction on the live connection,** not a file swap.
  - It deletes every row of `projects`, `tags`, `entries`, `entry_tags`, `settings` and `month_overrides`, then inserts the backup's rows with their original ids.
  - It is atomic: a failure rolls back, and the current data stays as it was. There is no connection to reopen and no WAL file to juggle.
  - Every reader, plan 7's tray loop included, sees all the old data or all the new data.
  - `schema_version` is not touched, because the database is already at the current version.
- **D4. Version checks.** A backup carries `"app": "tallyhour"`, `"kind": "backup"`, `"schema": 1` (the backup format) and `"db_version"` (the source's highest migration).
  - Wrong `app` or `kind`, or not JSON at all: refused as not a backup.
  - `schema > 1` or `db_version > Database::latest_version()`: refused as made by a newer Tallyhour.
  - Header fine but body malformed, or any constraint fails during the replace: refused as damaged, and nothing changes.
  - A saved settings blob that fails `Settings::validate` counts as damaged.
- **D5. Safety first.**
  - The safety copy `tallyhour-before-restore-YYYY-MM-DD_HHMMSS.db` (local time) is written beside the database file before the transaction starts.
  - If it cannot be written, for example because the name exists or the disk is full, the restore stops and nothing changes.
- **D6. Time zone.**
  - Clockify writes wall-clock times. They are read in this machine's local zone (`SystemZone`), and seconds are kept.
  - A fall-back (ambiguous) time takes the earliest instant, the existing `LocalZone` rule. A spring-forward gap skips the row with a reason.
  - The End Date column is used as written, so an entry that crosses midnight keeps its real end.
- **D7. Date order (spec 10 and 17).** Every Start Date and End Date value counts as evidence:
  - a 4-digit first part means year first;
  - otherwise, a first part above 12 means day first, and a second part above 12 means month first.
  - One kind of evidence fixes the order. None means ambiguous, and the preview asks "Day first / Month first" and shows no figures until the user picks. Two kinds means the whole file is refused as mixed.
  - Times are read per value: 24-hour, or 12-hour with AM/PM, with optional seconds. The format line says "12-hour" if any time had AM/PM.
  - Clockify's US default is not assumed.
- **D8. Rows.**
  - Used columns, matched by header with case and surrounding spaces ignored and a UTF-8 BOM stripped: Project, Description, Tags, Billable, Start Date, Start Time, End Date, End Time. The last four are required.
  - Every other column (Client, Task, User, Group, Email, Duration, rates) is ignored.
  - Rows are skipped, each with a reason shown in the preview, for:
    - an unreadable date or time;
    - a missing end;
    - an end not after the start (zero length included, as the app's own "end time equals start time" rule);
    - a skipped local time;
    - a Billable value other than Yes, No, True or False (any case). An empty Billable means No.
  - Rows whose fields are all empty are ignored and not counted.
- **D9. Duplicates and the catalog (spec 10).**
  - An exact duplicate has the same start ms, end ms and description. It is checked against finished entries in the database and against earlier rows of the same file, and counted apart from skipped rows.
  - Projects and tags match existing ones case-insensitively (Rust `to_lowercase`, as `CatalogService::create_tag`). Archived projects count as existing. The first spelling in the file wins for new ones.
  - New projects get the palette colors in turn, after the existing projects (`ProjectPalette`), and are billable by default (mockup).
  - Tags are split on commas, trimmed, and de-duplicated per entry.
- **D10. Size caps protect the memory-limited machine:** 50 MB for an import, 100 MB for a backup. A bigger file is refused before it is read.
- **D11. Copy built from data is made in Rust:** the preview figures, skip lines, the import button label, the restore warning and the done toasts. The UI keeps only fixed strings (ruling F12 pattern, as plans 5–7).

## Global Constraints

- **All plan 1–7 Global Constraints still apply:**
  - toolchain 1.98.1 and exact pins;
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
  - Rust: one responsibility per file; types in `types/`, constants in `constants/`, logic in `impl` blocks, test helpers in `tests/support/mod.rs`.
  - TypeScript: types in `types/`, constants in `constants/`, helpers as class methods.
  - No duplicated logic. Task 7 moves the plan-5 save-path rules out of `ExportService` so backup reuses them.
- **Database safety:**
  - An import is one transaction.
  - A restore is a safety copy, then one transaction.
  - A failure in either leaves the database exactly as it was, and the tests prove it.
- **No filesystem in the webview.** `src-tauri/capabilities/default.json` keeps `"permissions": ["core:default"]`. No command takes a path from the UI.
- **Copy.** Exact. Taken from the mockup unless marked *plan*.
  - **Data card:**
    - buttons `Import from Clockify (CSV)…`, `Back up (JSON)`, `Restore from backup (JSON)…` (existing);
    - note `Import reads Clockify's Detailed report CSV and creates missing projects and tags.` (mockup; replaces `Import and backup come in a later version.`).
  - **Import dialog** *plan*:
    - title `Import from Clockify`;
    - when the order is unknown: question `Which order are the dates in?`, sample `The first date in the file is 03/04/2026.`, options `Day first (31/12)` and `Month first (12/31)`, and the waiting line `Pick the date order to see what will be imported.`;
    - figures (Rust), in this order:
      - `Format` → `MM/DD/YYYY · 12-hour`;
      - `Rows in the file` → `3`;
      - `Dates` → `Nov 3 – Nov 13, 2026`, from `Period::label`, omitted when nothing is importable;
      - `New entries` → `2`;
      - `Already in Tallyhour` → `0`;
      - `Skipped` → `1`;
      - `New projects` → `1`;
      - `New tags` → `2`.
      - Numbers are grouped with `MoneyFormat::group_thousands`, as in `1,204`.
    - Format labels are `DD/MM/YYYY`, `MM/DD/YYYY` and `YYYY-MM-DD`, then ` · `, then `24-hour` or `12-hour`.
    - Lists: headings `New projects`, `New tags` (names joined with `, `), `Skipped rows` (`Line 5: the end is not after the start`), and `… and 5 more`. At most 20 skip lines are shown.
    - Skip reasons:
      - `unreadable date`;
      - `unreadable time`;
      - `no end time`;
      - `the end is not after the start`;
      - `that time does not exist on this date` (core `SPAN_SKIPPED_TIME`);
      - `billable must be Yes or No`.
    - Buttons: `Cancel`, and the primary button with Rust's label:
      - `Import 2 entries` or `Import 1 entry`;
      - `Import` while the order is unknown, disabled;
      - `Nothing new to import` when there is nothing to import, disabled.
    - Done toast (Rust): `Imported 1,204 entries from Clockify` (mockup), plus ` · 3 new projects` and ` · 5 new tags` when non-zero, in the singular for 1.
  - **Import refusals** (`invalid_input`, toasted):
    - `Not a Clockify Detailed report CSV (missing column End Time)`;
    - `That file has no rows` (mockup);
    - `The file is not UTF-8 text. Export it from Clockify again.`;
    - `The dates in this file use more than one order`;
    - `That file could not be read as CSV`;
    - `That file is too large (over 50 MB)`;
    - `Pick the file again`;
    - `Pick the date order first`;
    - `Nothing new to import`.
  - **Backup** *plan*:
    - dialog filter `Tallyhour backup` (`json`);
    - default name `tallyhour-backup-2026-12-13.json`;
    - toast: the existing `MESSAGES.exportSaved` (`Saved tallyhour-backup-2026-12-13.json`).
  - **Restore dialog** *plan*:
    - title `Restore from backup`;
    - figures (Rust), in this order:
      - `Backup made` → `Dec 13, 2026 10:15`;
      - `Entries`, `Projects`, `Tags`;
      - `Months with different hours`;
      - `Dates`, omitted with no entries;
      - `Running timer` → `Yes` or `No`.
    - Warning (Rust): `Restoring replaces all data in Tallyhour, including 5 entries now. The current database is copied next to it first.` (`1 entry` in the singular.)
    - Buttons `Cancel`, and `Replace all data` (`variant="stop"`).
    - Done toast (Rust): `Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db`.
  - **Restore refusals:**
    - `This file is not a Tallyhour backup`;
    - `This backup was made by a newer Tallyhour. Update the app to restore it.`;
    - `This backup is damaged, so nothing was restored`;
    - `That file is too large (over 100 MB)`;
    - `Pick the file again`.
- **Commands** (8, all snake_case):
  - `import_clockify_pick() -> Option<ImportPreview>`;
  - `import_clockify_preview(date_order: DateOrder) -> ImportPreview`;
  - `import_clockify_commit(date_order: Option<DateOrder>) -> ImportDone`;
  - `import_clockify_cancel()`;
  - `backup_save() -> Option<ExportSaved>`;
  - `restore_pick() -> Option<RestorePreview>`;
  - `restore_confirm() -> RestoreDone`;
  - `restore_cancel()`.

## Review Focus

1. **A day/month-ambiguous file** (every day is 12 or less) must ask before anything is written. It must never import on a guess.
   - A file where one row shows `25/11` must be detected as day first.
   - A file holding both `13/01` and `01/13` must be refused whole.
   - Tests: Tasks 2, 8 and 11.
2. **Importing the same file twice** must write nothing the second time. The preview says `Nothing new to import`, and commit is refused. A row repeated inside one file is imported once.
   - Tests: Tasks 3, 8 and 10.
3. **A restore that fails part-way** (damaged backup, two running entries, an entry pointing to a missing project, invalid settings, or a safety copy that cannot be written) must leave every current row untouched. No replace may ever happen without a safety copy on disk.
   - Tests: Tasks 6 and 9.
4. **Real Clockify quirks:**
   - BOM;
   - quoted descriptions with commas, doubled quotes and line breaks (line numbers still right);
   - Client and Duration columns present;
   - `12:15:00 AM`, `9:05 pm`;
   - an entry crossing midnight;
   - zero-length entries;
   - a DST gap;
   - project names differing only in case from an existing or archived project.
   - Tests: Tasks 1–3.
5. **Double clicks and cancels:**
   - a second Import or Restore click while a dialog is opening opens nothing more;
   - Cancel or Escape clears the staged file;
   - a cancelled OS dialog shows nothing;
   - a failed commit keeps the preview open with a toast.
   - Tests: Tasks 10 and 11.

---

## File structure

```
crates/tallyhour-core/
  Cargo.toml                         + csv (workspace)
  src/lib.rs                         + pub mod clockify
  src/constants/mod.rs               Clockify headers, messages, format labels
  src/types/mod.rs                   + clockify, import_plan, clockify_error
  src/types/clockify.rs              ClockifyColumn, ClockifyRecord, ClockifyTable, DateOrder (ts), DateDetection,
                                     ClockStyle, ImportRow, SkipReason, SkippedRow, RowsRead
  src/types/import_plan.rs           EntryKey, CatalogRef<Id>, PlannedEntry, ImportCatalog, ImportPlan
  src/types/clockify_error.rs        ClockifyError
  src/clockify/{mod,columns,table,values,date_order,rows,planner}.rs
  tests/fixtures/clockify/{us_12h_bom,dmy_24h,iso,ambiguous,mixed,missing_column,header_only}.csv
  tests/{clockify_table,clockify_values,clockify_plan}.rs
crates/tallyhour-store/
  Cargo.toml                         + serde (workspace)
  src/lib.rs                         + pub mod backup, types
  src/constants/mod.rs               backup header values and messages
  src/error.rs                       + StoreError::InvalidBackup(String)
  src/database.rs                    + Database::latest_version
  src/types/{mod,import_counts,backup}.rs
  src/repos/entries.rs               + keys_between, count; insert becomes pub(crate)
  src/repos/import.rs                ImportRepo::apply
  src/backup/{mod,reader,json,restorer,safety_copy}.rs
  tests/{import,backup,restore}.rs   tests/support/mod.rs (+ seeded)
src-tauri/
  src/constants/mod.rs               // Import and backup
  src/errors/app_error.rs            + From<ClockifyError>; InvalidBackup -> InvalidInput
  src/types/{file_filter,picked_file,staged_backup,figure_row,import_preview,import_done,
             restore_preview,restore_done}.rs
  src/services/{open_picker,save_target,picked_file_reader,staging,import_service,
                backup_service,restore_service,safety_copy_name}.rs
  src/services/{save_picker,export_service,project_palette}.rs   (FileFilter, SaveTarget, next_n)
  src/views/{import_mapper,restore_mapper}.rs
  src/app/pending_files.rs           PendingFiles (managed)
  src/app/{app_builder,command_registry}.rs
  src/commands/{imports,backups}.rs
  tests/{picked_files,import_service,backup_service,ipc}.rs  tests/support/mod.rs (+ Ipc::pending)
ui/src/
  types/generated/{DateOrder,FigureRow,ImportPreview,ImportDone,RestorePreview,RestoreDone}.ts
  types/api.ts (+ ImportApi, BackupApi)  types/data.ts (OrderOption)
  constants/{commands,settings,data,mock}.ts
  services/{ImportService,BackupService}.ts
  stores/{ImportStore,BackupStore,DataSync}.ts
  components/Segmented.svelte        value may be null
  screens/settings/{DataCard,ImportDialog,RestoreDialog,FigureList,SettingsScreen}.svelte
  App.svelte
  test/DataFixture.ts  stores/__tests__/support/{FakeImportApi,FakeBackupApi}.ts
  dev/MockData.ts  dev/MockBackend.ts
```

---

### Task 1: Clockify CSV table (core)

**Files:**
- Modify: `crates/tallyhour-core/Cargo.toml` (`csv = { workspace = true }`), `src/lib.rs`, `src/types/mod.rs`, `src/constants/mod.rs`
- Create: `src/types/clockify.rs` (the table types only for now), `src/types/clockify_error.rs`, `src/clockify/{mod,columns,table}.rs`, and the 7 fixtures under `tests/fixtures/clockify/`
- Test: `crates/tallyhour-core/tests/clockify_table.rs` (new)

**Interfaces:**
- Produces:
  - `types/clockify.rs`:
    ```rust
    pub enum ClockifyColumn { Project, Description, Tags, Billable, StartDate, StartTime, EndDate, EndTime } // Copy, Eq, Hash
    pub struct ClockifyRecord { pub line: u64, pub project: String, pub description: String, pub tags: String,
        pub billable: String, pub start_date: String, pub start_time: String, pub end_date: String, pub end_time: String }
    pub struct ClockifyTable { pub records: Vec<ClockifyRecord> }
    ```
    - Both derive `Debug, Clone, PartialEq, Eq`.
    - Every field is trimmed. A missing optional column gives `""`.
    - `line` is the 1-based line where the record starts (`csv::Position::line`), with the header on line 1.
  - `ClockifyColumn::header(&self) -> &'static str` (`"Start Date"`, …) and `::required(&self) -> bool` (true for the four date and time columns), in `clockify/columns.rs`. The header texts live in constants.
  - `ClockifyError` (`thiserror`, `Debug, Clone, PartialEq, Eq`):
    - `NotUtf8`;
    - `MissingColumn(&'static str)`;
    - `NoRows`;
    - `MixedDateOrders`;
    - `Unreadable`.
    - Each `Display` is the exact refusal copy in Global Constraints; `MissingColumn` uses the header, as in `… (missing column End Time)`.
  - `ClockifyTable::read(bytes: &[u8]) -> Result<ClockifyTable, ClockifyError>`:
    - strip a leading `EF BB BF` itself (do not rely on the reader);
    - use `csv::ReaderBuilder` with `flexible(true)` and `has_headers(true)`;
    - a UTF-8 error is `NotUtf8`, any other csv error `Unreadable`;
    - headers are matched case-insensitively after trimming;
    - the first missing required column, in enum order, is the error;
    - records whose fields are all empty are dropped;
    - no records means `NoRows`.
- Fixtures. Write them with `printf` so the bytes are exact, and check the BOM with `head -c3 tests/fixtures/clockify/us_12h_bom.csv | xxd`.
  - `us_12h_bom.csv` (BOM, the full Clockify header with Client, Task, User, Group, Email, Duration (h), Duration (decimal), Billable Rate (USD), Billable Amount (USD)), with three rows:
    1. line 2: `Platform API,Acme,"Rate limiter, phase 1",…,"backend, api",Yes,11/03/2026,09:30:00 AM,11/03/2026,12:00:00 PM,…`;
    2. line 3, a two-line description: project empty, description `"Said ""hi""` newline `to the team"`, no tags, `No`, `11/13/2026,11:45:00 PM,11/14/2026,12:15:00 AM`;
    3. line 5: `Meetings,…,Standup,…,team,Yes,11/04/2026,10:00:00 AM,11/04/2026,10:00:00 AM` (zero length).
  - `dmy_24h.csv` (8 used columns only):
    - `Platform API,Webhooks,backend,Yes,25/11/2026,09:00:00,25/11/2026,17:30:00`;
    - `Platform API,Webhooks,backend,Yes,03/12/2026,09:00,03/12/2026,10:15`.
  - `iso.csv`: one row, `2026-11-03` dates and 24-hour times.
  - `ambiguous.csv`: rows dated `03/04/2026` and `05/06/2026`, 24-hour.
  - `mixed.csv`: rows dated `13/01/2026` and `01/13/2026`.
  - `missing_column.csv`: header without `End Time`, one row.
  - `header_only.csv`: the 8-column header and an empty line.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/clockify_table.rs
const US: &[u8] = include_bytes!("fixtures/clockify/us_12h_bom.csv");

#[test]
fn reads_clockify_rows_with_bom_quotes_and_line_breaks() {
    let table = ClockifyTable::read(US).unwrap();
    assert_eq!(table.records.len(), 3);
    let first = &table.records[0];
    assert_eq!((first.line, first.project.as_str(), first.description.as_str()), (2, "Platform API", "Rate limiter, phase 1"));
    assert_eq!((first.tags.as_str(), first.billable.as_str()), ("backend, api", "Yes"));
    assert_eq!((first.start_date.as_str(), first.start_time.as_str()), ("11/03/2026", "09:30:00 AM"));
    assert_eq!(table.records[1].description, "Said \"hi\"\nto the team");
    assert_eq!((table.records[1].line, table.records[2].line), (3, 5));
}
#[test]
fn matches_headers_ignoring_case_and_spaces_and_defaults_optional_columns() {
    let csv = b" start date ,START TIME,End Date,end time\n11/03/2026,09:00,11/03/2026,10:00\n";
    let record = &ClockifyTable::read(csv).unwrap().records[0];
    assert_eq!((record.project.as_str(), record.billable.as_str(), record.end_time.as_str()), ("", "", "10:00"));
}
#[test]
fn refuses_files_that_are_not_clockify_reports() {
    assert_eq!(ClockifyTable::read(include_bytes!("fixtures/clockify/missing_column.csv")).unwrap_err().to_string(),
        "Not a Clockify Detailed report CSV (missing column End Time)");
    assert_eq!(ClockifyTable::read(include_bytes!("fixtures/clockify/header_only.csv")), Err(ClockifyError::NoRows));
    assert_eq!(ClockifyTable::read(b"Start Date,Start Time,End Date,End Time\n\xff\xfe,1,2,3\n"), Err(ClockifyError::NotUtf8));
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour-core --test clockify_table -- --test-threads=1`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** the dependency, types, error, constants, `ClockifyColumn` and `ClockifyTable::read`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git add crates/tallyhour-core Cargo.lock && git commit -m "feat(core): read Clockify detailed report CSV"`

---

### Task 2: Clockify values and date-order detection (core)

**Files:**
- Modify: `crates/tallyhour-core/src/types/clockify.rs`, `src/clockify/mod.rs`, `src/constants/mod.rs`
- Create: `src/clockify/{values,date_order}.rs`
- Test: `crates/tallyhour-core/tests/clockify_values.rs` (new)

**Interfaces:**
- Consumes: Task 1.
- Produces:
  - In `types/clockify.rs`:
    ```rust
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
    #[serde(rename_all = "snake_case")]
    pub enum DateOrder { DayFirst, MonthFirst, YearFirst }
    pub enum DateDetection { Known(DateOrder), Ambiguous }      // Debug, Clone, Copy, PartialEq, Eq
    pub enum ClockStyle { H24, H12 }                             // Debug, Clone, Copy, PartialEq, Eq
    ```
  - `ClockifyValues` (in `clockify/values.rs`):
    - `date(text: &str, order: DateOrder) -> Option<NaiveDate>`:
      - three numeric parts split by one of `/`, `-` or `.` (the same one twice);
      - the year has exactly 4 digits, first for `YearFirst` and last otherwise;
      - day and month have 1–2 digits;
      - an impossible date gives `None`.
    - `time(text: &str) -> Option<(NaiveTime, ClockStyle)>`:
      - `H:MM`, `HH:MM` or `HH:MM:SS`, optionally followed by AM or PM in any case, with or without a space;
      - with AM/PM the hour is 1–12, and `12 AM` is 00.
    - `billable(text: &str) -> Option<bool>`: Yes/True → `true`, No/False/empty → `false`, in any case; anything else gives `None`.
    - `tags(text: &str) -> Vec<String>`: split on `,`, trimmed, empties dropped, de-duplicated case-insensitively, first spelling kept.
  - `DateOrderDetector::detect(table: &ClockifyTable) -> Result<DateDetection, ClockifyError>`, using the D7 evidence rule over every non-empty `start_date` and `end_date`:
    - year-first evidence mixed with any non-year-first date, or both day-first and month-first evidence, gives `Err(MixedDateOrders)`;
    - one kind of evidence gives `Known`;
    - none gives `Ambiguous`.
  - `DateOrder::label(&self) -> &'static str` (`DD/MM/YYYY`, `MM/DD/YYYY`, `YYYY-MM-DD`) and `ClockStyle::label(&self)` (`24-hour`, `12-hour`), in `clockify/values.rs`, with the texts in constants.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/clockify_values.rs
use DateOrder::*;
#[test]
fn parses_dates_in_each_order() {
    assert_eq!(ClockifyValues::date("11/03/2026", MonthFirst), Some(d(2026, 11, 3)));
    assert_eq!(ClockifyValues::date("25/11/2026", DayFirst), Some(d(2026, 11, 25)));
    assert_eq!(ClockifyValues::date("25.11.2026", DayFirst), Some(d(2026, 11, 25)));
    assert_eq!(ClockifyValues::date("2026-11-03", YearFirst), Some(d(2026, 11, 3)));
    for (text, order) in [("11/03/26", MonthFirst), ("31/02/2026", DayFirst), ("11/03/2026", YearFirst), ("11/03-2026", MonthFirst), ("", DayFirst)] {
        assert_eq!(ClockifyValues::date(text, order), None, "{text}");
    }
}
#[test]
fn parses_12_and_24_hour_times_with_optional_seconds() {
    assert_eq!(ClockifyValues::time("09:30:00 AM"), Some((t(9, 30, 0), ClockStyle::H12)));
    assert_eq!(ClockifyValues::time("12:15:00 AM"), Some((t(0, 15, 0), ClockStyle::H12)));
    assert_eq!(ClockifyValues::time("12:00:00 PM"), Some((t(12, 0, 0), ClockStyle::H12)));
    assert_eq!(ClockifyValues::time("9:05pm"), Some((t(21, 5, 0), ClockStyle::H12)));
    assert_eq!(ClockifyValues::time("17:30:15"), Some((t(17, 30, 15), ClockStyle::H24)));
    for text in ["13:00 PM", "25:00", "9.30", ""] { assert_eq!(ClockifyValues::time(text), None, "{text}"); }
}
#[test]
fn reads_billable_and_tags() {
    assert_eq!([ "Yes", "no", "TRUE", "", "maybe" ].map(ClockifyValues::billable), [Some(true), Some(false), Some(true), Some(false), None]);
    assert_eq!(ClockifyValues::tags("backend, api,  backend ,,Team, team"), vec!["backend", "api", "Team"]);
}
#[test]
fn detects_the_date_order_or_asks() {
    let detect = |bytes: &[u8]| DateOrderDetector::detect(&ClockifyTable::read(bytes).unwrap());
    assert_eq!(detect(include_bytes!("fixtures/clockify/us_12h_bom.csv")), Ok(DateDetection::Known(MonthFirst)));
    assert_eq!(detect(include_bytes!("fixtures/clockify/dmy_24h.csv")), Ok(DateDetection::Known(DayFirst)));
    assert_eq!(detect(include_bytes!("fixtures/clockify/iso.csv")), Ok(DateDetection::Known(YearFirst)));
    assert_eq!(detect(include_bytes!("fixtures/clockify/ambiguous.csv")), Ok(DateDetection::Ambiguous));
    assert_eq!(detect(include_bytes!("fixtures/clockify/mixed.csv")), Err(ClockifyError::MixedDateOrders));
    assert_eq!((DayFirst.label(), ClockStyle::H12.label()), ("DD/MM/YYYY", "12-hour"));
}
```

(`d` comes from `tests/support`. `t(h, m, s)` is a local helper: `NaiveTime::from_hms_opt(h, m, s).unwrap()`.)
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-core --test clockify_values -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, `ClockifyValues`, `DateOrderDetector` and the labels.
- [ ] **Step 4: Run it again.** Expected: PASS. Rerun `clockify_table`.
- [ ] **Step 5: Commit.** `git commit -m "feat(core): Clockify value parsing and date-order detection"`

---

### Task 3: Rows to UTC and the import plan (core)

**Files:**
- Modify: `crates/tallyhour-core/src/types/{clockify,mod}.rs`, `src/clockify/mod.rs`, `tests/support/mod.rs` (`archived`, `pub tag`)
- Create: `src/types/import_plan.rs`, `src/clockify/{rows,planner}.rs`
- Test: `crates/tallyhour-core/tests/clockify_plan.rs` (new)

**Interfaces:**
- Consumes: Tasks 1–2; `LocalZone`, `FixedOffsetZone`; `Project`, `Tag`, `ProjectId`, `TagId`.
- Produces:
  - In `types/clockify.rs`:
    ```rust
    pub struct ImportRow { pub line: u64, pub project: Option<String>, pub description: String, pub tags: Vec<String>,
        pub billable: bool, pub start_utc_ms: i64, pub end_utc_ms: i64, pub start_date: NaiveDate }
    pub enum SkipReason { BadDate, BadTime, NoEnd, EndNotAfterStart, SkippedLocalTime, BadBillable } // Copy, Eq
    pub struct SkippedRow { pub line: u64, pub reason: SkipReason }                                 // Clone, Eq
    pub struct RowsRead { pub rows: Vec<ImportRow>, pub skipped: Vec<SkippedRow>, pub clock: ClockStyle, pub row_count: usize }
    ```
  - `types/import_plan.rs`:
    ```rust
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    pub struct EntryKey { pub start_utc_ms: i64, pub end_utc_ms: i64, pub description: String }
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum CatalogRef<Id> { Existing(Id), New(usize) }      // New indexes ImportPlan.new_projects / new_tags
    pub struct PlannedEntry { pub description: String, pub project: Option<CatalogRef<ProjectId>>,
        pub tags: Vec<CatalogRef<TagId>>, pub billable: bool, pub start_utc_ms: i64, pub end_utc_ms: i64 }
    pub struct ImportCatalog<'a> { pub projects: &'a [Project], pub tags: &'a [Tag] }
    pub struct ImportPlan { pub entries: Vec<PlannedEntry>, pub new_projects: Vec<String>, pub new_tags: Vec<String>,
        pub duplicates: usize, pub skipped: Vec<SkippedRow>, pub row_count: usize, pub clock: ClockStyle,
        pub first_date: Option<NaiveDate>, pub last_date: Option<NaiveDate> }
    ```
  - `ClockifyRows::read(table: &ClockifyTable, order: DateOrder, zone: &dyn LocalZone) -> RowsRead`.
    - Each record gives a row or one skip, checked in this order:
      1. empty end date or end time → `NoEnd`;
      2. an unreadable start or end date → `BadDate`;
      3. an unreadable time → `BadTime`;
      4. an unreadable billable value → `BadBillable`;
      5. `zone.utc_ms` returning `None` → `SkippedLocalTime`;
      6. `end <= start` → `EndNotAfterStart`.
    - An empty project is `None`.
    - `clock` is `H12` if any parsed time had AM/PM.
    - `row_count` is `table.records.len()`.
  - `RowsRead::utc_range(&self) -> Option<(i64, i64)>`: `(min start, max start + 1)` over the rows, for the store's key query.
  - `ImportPlanner::plan(read: RowsRead, catalog: ImportCatalog<'_>, existing: &HashSet<EntryKey>) -> ImportPlan`:
    - rows in file order;
    - a key in `existing`, or already taken by an earlier row, adds 1 to `duplicates` and nothing else;
    - project and tag names resolve per D9 to `Existing` ids, or to the index of the first-spelled new name;
    - `first_date` and `last_date` come from the planned entries' `start_date`.
    - New names only ever come from rows that are planned, never from duplicates or skipped rows.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/clockify_plan.rs
fn read(bytes: &[u8], order: DateOrder, zone: &dyn LocalZone) -> RowsRead { ClockifyRows::read(&ClockifyTable::read(bytes).unwrap(), order, zone) }
fn csv(rows: &[&str]) -> Vec<u8> { format!("Project,Description,Tags,Billable,Start Date,Start Time,End Date,End Time\n{}\n", rows.join("\n")).into_bytes() }

#[test]
fn reads_rows_in_the_local_zone_across_midnight() {
    let read = read(US, MonthFirst, &FixedOffsetZone::new(0));
    assert_eq!(read.row_count, 3);
    assert_eq!(read.skipped, vec![SkippedRow { line: 5, reason: SkipReason::EndNotAfterStart }]);
    assert_eq!((read.rows[0].start_utc_ms, read.rows[0].end_utc_ms), (utc(2026, 11, 3, 9, 30), utc(2026, 11, 3, 12, 0)));
    assert_eq!((read.rows[0].project.as_deref(), read.rows[0].tags.clone(), read.rows[0].billable), (Some("Platform API"), vec!["backend".to_string(), "api".to_string()], true));
    assert_eq!((read.rows[1].start_utc_ms, read.rows[1].end_utc_ms), (utc(2026, 11, 13, 23, 45), utc(2026, 11, 14, 0, 15)));
    assert_eq!((read.rows[1].project.clone(), read.rows[1].billable, read.clock), (None, false, ClockStyle::H12));
    assert_eq!(read.utc_range(), Some((utc(2026, 11, 3, 9, 30), utc(2026, 11, 13, 23, 45) + 1)));
    let tehran = read(US, MonthFirst, &FixedOffsetZone::new(210)); // UTC+3:30
    assert_eq!(tehran.rows[0].start_utc_ms, utc(2026, 11, 3, 6, 0));
}
#[test]
fn skips_bad_rows_with_a_reason() {
    let bytes = csv(&[",a,,Yes,11/31/2026,09:00,11/31/2026,10:00", ",b,,Yes,11/02/2026,9.30,11/02/2026,10:00",
        ",c,,Yes,11/02/2026,09:00,,", ",d,,maybe,11/02/2026,09:00,11/02/2026,10:00", ",e,,No,11/02/2026,10:00,11/02/2026,09:00"]);
    let reasons: Vec<_> = read(&bytes, MonthFirst, &FixedOffsetZone::new(0)).skipped.iter().map(|s| (s.line, s.reason)).collect();
    assert_eq!(reasons, vec![(2, SkipReason::BadDate), (3, SkipReason::BadTime), (4, SkipReason::NoEnd), (5, SkipReason::BadBillable), (6, SkipReason::EndNotAfterStart)]);
}
#[test]
fn a_time_skipped_by_dst_is_reported() {
    // GapZone: a local test zone that is UTC except that 2026-03-29 02:30 does not exist.
    let read = read(&csv(&[",gap,,No,03/29/2026,02:30,03/29/2026,03:30"]), MonthFirst, &GapZone);
    assert_eq!(read.skipped[0].reason, SkipReason::SkippedLocalTime);
}
#[test]
fn plans_matches_and_drops_duplicates() {
    let bytes = csv(&["platform api,Spec,Backend,Yes,11/02/2026,09:00,11/02/2026,10:00", // existing project + tag, any case
        "Ops,Deploy,api,No,11/03/2026,09:00,11/03/2026,10:00",                           // new project + new tag
        "ops,Deploy,API,No,11/04/2026,09:00,11/04/2026,10:00",                           // same new names, other case
        "Ops,Deploy,api,No,11/03/2026,09:00,11/03/2026,10:00",                           // repeated row in the file
        ",Old,,Yes,11/05/2026,09:00,11/05/2026,10:00"]);                                 // already in the database
    let existing = HashSet::from([EntryKey { start_utc_ms: utc(2026, 11, 5, 9, 0), end_utc_ms: utc(2026, 11, 5, 10, 0), description: "Old".into() }]);
    let (projects, tags) = (vec![archived(1, "Platform API")], vec![tag(4, "backend")]);
    let plan = ImportPlanner::plan(read(&bytes, MonthFirst, &FixedOffsetZone::new(0)), ImportCatalog { projects: &projects, tags: &tags }, &existing);
    assert_eq!((plan.new_projects.clone(), plan.new_tags.clone(), plan.duplicates, plan.row_count), (vec!["Ops".to_string()], vec!["api".to_string()], 2, 5));
    assert_eq!(plan.entries.len(), 3);
    assert_eq!((plan.entries[0].project, plan.entries[0].tags.clone()), (Some(CatalogRef::Existing(ProjectId(1))), vec![CatalogRef::Existing(TagId(4))]));
    assert_eq!((plan.entries[2].project, plan.entries[2].tags.clone()), (Some(CatalogRef::New(0)), vec![CatalogRef::New(0)]));
    assert_eq!((plan.first_date, plan.last_date), (Some(d(2026, 11, 2)), Some(d(2026, 11, 4))));
}
```

`archived(id, name)` and `tag(id, name)` are small helpers in `tests/support/mod.rs`. `archived` builds a `Project` with `archived: true`. The existing `tag` helper there is private; make it `pub`.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-core --test clockify_plan -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, `ClockifyRows::read`, `RowsRead::utc_range` and `ImportPlanner::plan`.
- [ ] **Step 4: Run it again.** Expected: PASS. Then run `cargo clippy -p tallyhour-core --all-targets -- -D warnings`.
- [ ] **Step 5: Commit.** `git commit -m "feat(core): Clockify rows in the local zone and the import plan"`

---

### Task 4: The import writer, one transaction (store)

**Files:**
- Modify: `crates/tallyhour-store/src/{lib.rs,repos/mod.rs,repos/entries.rs}`, `tests/support/mod.rs`
- Create: `src/types/{mod,import_counts}.rs`, `src/repos/import.rs`
- Test: `crates/tallyhour-store/tests/import.rs` (new)

**Interfaces:**
- Consumes: Task 3 (`ImportPlan`, `CatalogRef`, `EntryKey`); `ProjectRepo::create`, `TagRepo::create`.
- Produces:
  - `EntryRepo::keys_between(&self, from_utc_ms: i64, to_utc_ms: i64) -> Result<HashSet<EntryKey>, StoreError>`: finished entries only (`end_utc IS NOT NULL`), starting in `[from, to)`.
  - `EntryRepo::count(&self) -> Result<i64, StoreError>`: all entries.
  - `EntryRepo::insert` becomes `pub(crate)`. The import reuses it, so the entry and tag SQL is written once.
  - `types/import_counts.rs`: `pub struct ImportCounts { pub entries: usize, pub projects: usize, pub tags: usize }` (`Debug, PartialEq, Eq`).
  - `ImportRepo::new(db).apply(&self, plan: &ImportPlan, colors: &[&str]) -> Result<ImportCounts, StoreError>`:
    - all inside one `unchecked_transaction`;
    - creates `plan.new_projects[i]` with `colors[i]`, billable by default and no estimate, then `plan.new_tags`;
    - maps `CatalogRef::New(i)` to the created ids and inserts every entry with its tags;
    - commits once. Any error drops the transaction, so nothing is written.
    - Fewer colors than new projects is `StoreError::InvalidEntry("a color is needed for each new project")`, checked before writing.
  - Test support: `seeded(db: &Database) -> (ProjectId, TagId)`. It adds project `Platform API` and tag `backend`, and Task 5 reuses it.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/import.rs
#[test]
fn applies_the_plan_creating_projects_tags_and_entries() {
    let db = migrated(); let (api, backend) = seeded(&db);
    let plan = plan(vec!["Ops"], vec!["api"], vec![
        planned("Spec", Some(CatalogRef::Existing(api)), vec![CatalogRef::Existing(backend), CatalogRef::New(0)], 1_000, 61_000),
        planned("Deploy", Some(CatalogRef::New(0)), vec![], 70_000, 130_000)]);
    assert_eq!(ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]).unwrap(), ImportCounts { entries: 2, projects: 1, tags: 1 });
    let ops = ProjectRepo::new(&db).list(true).unwrap().into_iter().find(|p| p.name == "Ops").unwrap();
    assert_eq!((ops.color.as_str(), ops.billable_default, ops.estimate_minutes), ("#2BB3A3", true, None));
    let spec = EntryRepo::new(&db).list_between(0, 100_000).unwrap().into_iter().find(|e| e.description == "Spec").unwrap();
    assert_eq!(spec.tag_ids.len(), 2);
}
#[test]
fn a_failing_row_rolls_the_whole_import_back() {
    let db = migrated(); seeded(&db);
    let plan = plan(vec!["Ops"], vec!["api"], vec![
        planned("ok", Some(CatalogRef::New(0)), vec![CatalogRef::New(0)], 1_000, 61_000),
        planned("bad", Some(CatalogRef::Existing(ProjectId(999))), vec![], 70_000, 130_000)]); // FK fails
    assert!(ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]).is_err());
    assert_eq!(ProjectRepo::new(&db).list(true).unwrap().len(), 1);
    assert_eq!(TagRepo::new(&db).list().unwrap().len(), 1);
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 0);
}
#[test]
fn keys_cover_finished_entries_in_range_only() {
    let db = migrated(); let repo = EntryRepo::new(&db);
    repo.create(&finished("in", 1_000, 2_000)).unwrap(); repo.create(&finished("out", 9_000, 9_500)).unwrap();
    repo.start_timer(&draft("running"), 1_500).unwrap();
    assert_eq!(repo.keys_between(0, 5_000).unwrap(), HashSet::from([EntryKey { start_utc_ms: 1_000, end_utc_ms: 2_000, description: "in".into() }]));
}
```

`plan(new_projects, new_tags, entries)` and `planned(description, project, tags, start, end)` are local helpers that fill the other `ImportPlan` fields with empty or zero values.
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-store --test import -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** `keys_between`, `count`, `ImportCounts` and `ImportRepo::apply`.
- [ ] **Step 4: Run it again, then `--test entries` and `--test projects_tags`, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(store): transactional Clockify import writer"`

---

### Task 5: Backup document and its JSON (store)

**Files:**
- Modify: `crates/tallyhour-store/Cargo.toml` (`serde = { workspace = true }`), `src/{lib.rs,error.rs,database.rs,constants/mod.rs,types/mod.rs}`, `tests/support/mod.rs` (`rich`)
- Create: `src/types/backup.rs`, `src/backup/{mod,reader,json}.rs`
- Test: `crates/tallyhour-store/tests/backup.rs` (new)

**Interfaces:**
- Produces:
  - `types/backup.rs`. All types derive `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`, and the field names below are the JSON keys:
    ```rust
    pub struct BackupHeader { pub app: String, pub kind: String, pub schema: u32, pub db_version: i64 }
    pub struct BackupDocument { pub app: String, pub kind: String, pub schema: u32, pub db_version: i64,
        pub created_at_utc_ms: i64, pub projects: Vec<BackupProject>, pub tags: Vec<BackupTag>,
        pub entries: Vec<BackupEntry>, pub settings: Vec<BackupSetting>, pub month_overrides: Vec<BackupMonthOverride> }
    pub struct BackupProject { pub id: i64, pub name: String, pub color: String, pub billable_default: bool,
        pub estimate_minutes: Option<i64>, pub archived: bool, pub created_at: i64 }
    pub struct BackupTag { pub id: i64, pub name: String }
    pub struct BackupEntry { pub id: i64, pub description: String, pub project_id: Option<i64>, pub billable: bool,
        pub start_utc: i64, pub end_utc: Option<i64>, pub created_at: i64, pub updated_at: i64, pub tag_ids: Vec<i64> }
    pub struct BackupSetting { pub key: String, pub value: String }   // the raw settings row
    pub struct BackupMonthOverride { pub year_month: String, pub required_hours: u32 }
    ```
  - Constants:
    - `BACKUP_APP = "tallyhour"`, `BACKUP_KIND = "backup"`, `BACKUP_SCHEMA: u32 = 1`;
    - `BACKUP_NOT_A_BACKUP`, `BACKUP_NEWER`, `BACKUP_DAMAGED`, holding the exact refusal copy.
  - `StoreError::InvalidBackup(String)` (`#[error("{0}")]`).
  - `Database::latest_version() -> i64`: the last version in `MIGRATIONS`.
  - `BackupReader::new(db).snapshot(&self, now_ms: i64) -> Result<BackupDocument, StoreError>`:
    - every row of the six tables, ordered by id (`year_month` and `key` for the last two);
    - `tag_ids` ascending;
    - `db_version` is the database's applied version.
  - `BackupJson`:
    - `to_bytes(doc: &BackupDocument) -> Result<Vec<u8>, StoreError>`: pretty-printed;
    - `parse(bytes: &[u8]) -> Result<BackupDocument, StoreError>`:
      1. parse `BackupHeader` alone; failure, or a wrong app or kind, gives `InvalidBackup(BACKUP_NOT_A_BACKUP)`;
      2. `schema > BACKUP_SCHEMA` or `db_version > Database::latest_version()` gives `InvalidBackup(BACKUP_NEWER)`;
      3. the full parse failing gives `InvalidBackup(BACKUP_DAMAGED)`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/backup.rs — `rich(db)` (support): seeded + archived project "Old" (estimate 600) + tag "team",
// a finished entry 2026-11-02 09:00–10:00 UTC tagged backend+team, a running entry started 2026-12-13 09:00 UTC,
// saved default settings, month override 2026-12 = 120.
#[test]
fn snapshots_every_table() {
    let db = migrated(); rich(&db);
    let doc = BackupReader::new(&db).snapshot(1_765_620_900_000).unwrap();
    assert_eq!((doc.app.as_str(), doc.kind.as_str(), doc.schema, doc.db_version, doc.created_at_utc_ms), ("tallyhour", "backup", 1, 1, 1_765_620_900_000));
    assert_eq!((doc.projects.len(), doc.tags.len(), doc.entries.len(), doc.settings.len(), doc.month_overrides.len()), (2, 2, 2, 1, 1));
    assert_eq!(doc.projects[1].estimate_minutes, Some(600));
    assert_eq!(doc.entries[0].tag_ids, vec![1, 2]);
    assert_eq!(doc.entries.iter().filter(|e| e.end_utc.is_none()).count(), 1);
    assert_eq!(BackupJson::parse(&BackupJson::to_bytes(&doc).unwrap()).unwrap(), doc);
}
#[test]
fn refuses_other_files_newer_backups_and_damaged_ones() {
    let refused = |json: &str| match BackupJson::parse(json.as_bytes()) { Err(StoreError::InvalidBackup(m)) => m, other => panic!("{other:?}") };
    assert_eq!(refused("not json"), "This file is not a Tallyhour backup");
    assert_eq!(refused(r#"{"app":"tallyhour","kind":"export","schema":1,"db_version":1}"#), "This file is not a Tallyhour backup");
    assert_eq!(refused(r#"{"app":"tallyhour","kind":"backup","schema":2,"db_version":1}"#), "This backup was made by a newer Tallyhour. Update the app to restore it.");
    assert_eq!(refused(r#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":99}"#), "This backup was made by a newer Tallyhour. Update the app to restore it.");
    assert_eq!(refused(r#"{"app":"tallyhour","kind":"backup","schema":1,"db_version":1,"entries":"x"}"#), "This backup is damaged, so nothing was restored");
}
```

- [ ] **Step 2: Run it.** `cargo test -p tallyhour-store --test backup -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the dependency, the types, the error variant, `latest_version`, `BackupReader` and `BackupJson`.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(store): versioned JSON backup document"`

---

### Task 6: Restore in one transaction, and the safety copy (store)

**Files:**
- Modify: `crates/tallyhour-store/src/backup/mod.rs`
- Create: `src/backup/{restorer,safety_copy}.rs`
- Test: `crates/tallyhour-store/tests/restore.rs` (new)

**Interfaces:**
- Consumes: Task 5; `Settings::validate`; `support::tempdir`.
- Produces:
  - `Restorer::new(db).replace_all(&self, doc: &BackupDocument) -> Result<(), StoreError>`:
    1. Check the settings first: an `app` row that does not deserialize into `Settings` and pass `validate()` is `InvalidBackup(BACKUP_DAMAGED)`.
    2. Then, in one `unchecked_transaction`: delete `entry_tags`, `entries`, `tags`, `projects`, `settings`, `month_overrides`.
    3. Insert `projects`, `tags`, `entries`, `entry_tags`, `settings` and `month_overrides` with their ids.
    4. Commit.
    - A constraint violation (`ErrorCode::ConstraintViolation`) becomes `InvalidBackup(BACKUP_DAMAGED)`. Any other SQLite error stays `Sqlite`. Both roll back.
  - `SafetyCopy::write(db: &Database, target: &Path) -> Result<(), StoreError>`:
    - runs `VACUUM INTO ?1`;
    - refuses with `StoreError::Io(AlreadyExists)` when `target` exists, so a copy is never overwritten.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/restore.rs
fn without_time(mut doc: BackupDocument) -> BackupDocument { doc.created_at_utc_ms = 0; doc }

#[test]
fn restoring_replaces_everything_with_the_backup() {
    let source = migrated(); rich(&source);
    let doc = BackupReader::new(&source).snapshot(1).unwrap();
    let target = migrated(); seeded(&target); EntryRepo::new(&target).create(&finished("gone", 5, 6)).unwrap();
    Restorer::new(&target).replace_all(&doc).unwrap();
    assert_eq!(without_time(BackupReader::new(&target).snapshot(2).unwrap()), without_time(doc));
    assert!(EntryRepo::new(&target).running().unwrap().is_some());
}
#[test]
fn a_damaged_backup_changes_nothing() {
    let db = migrated(); rich(&db);
    let before = without_time(BackupReader::new(&db).snapshot(0).unwrap());
    let mut missing_project = before.clone(); missing_project.entries[0].project_id = Some(999);
    let mut two_running = before.clone(); two_running.entries[0].end_utc = None;
    let mut bad_settings = before.clone(); bad_settings.settings[0].value = "not json".into();
    for doc in [missing_project, two_running, bad_settings] {
        assert_eq!(Restorer::new(&db).replace_all(&doc), Err(StoreError::InvalidBackup("This backup is damaged, so nothing was restored".into())));
        assert_eq!(without_time(BackupReader::new(&db).snapshot(0).unwrap()), before);
    }
}
#[test]
fn the_safety_copy_is_a_full_database_and_never_overwrites() {
    let dir = tempdir(); let mut db = Database::open(&dir.join("tallyhour.db")).unwrap(); db.migrate().unwrap(); rich(&db);
    let copy = dir.join("tallyhour-before-restore-2026-12-13_101500.db");
    SafetyCopy::write(&db, &copy).unwrap();
    let mut opened = Database::open(&copy).unwrap(); opened.migrate().unwrap();
    assert_eq!(EntryRepo::new(&opened).count().unwrap(), 2);
    assert!(matches!(SafetyCopy::write(&db, &copy), Err(StoreError::Io(_))));
}
```

(`StoreError` does not derive `PartialEq`. Compare with `matches!(…, Err(StoreError::InvalidBackup(m)) if m == "…")` rather than adding the derive.)
- [ ] **Step 2: Run it.** `cargo test -p tallyhour-store --test restore -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** `Restorer::replace_all` and `SafetyCopy::write`.
- [ ] **Step 4: Run it again, then `--test backup`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(store): transactional restore and VACUUM INTO safety copy"`

---

### Task 7: File pickers, save target, capped reads and staging (app)

**Files:**
- Modify: `src-tauri/src/services/{mod,save_picker,export_service}.rs`, `src-tauri/src/commands/exports.rs`, `src-tauri/src/{types/mod.rs,constants/mod.rs,app/mod.rs,app/app_builder.rs}`, `src-tauri/tests/support/mod.rs`
- Create: `src-tauri/src/types/{file_filter,picked_file}.rs`, `src-tauri/src/services/{open_picker,save_target,picked_file_reader,staging}.rs`, `src-tauri/src/app/pending_files.rs`
- Test: `src-tauri/tests/picked_files.rs` (new); rerun `src-tauri/tests/export_service.rs`

**Interfaces:**
- Produces:
  - `FileFilter { pub label: &'static str, pub extension: &'static str }` (`Clone, Copy`), with `impl From<ExportFormat> for FileFilter`. Constants:
    - `CLOCKIFY_FILTER = FileFilter { label: "Clockify CSV", extension: "csv" }`;
    - `BACKUP_FILTER = FileFilter { label: "Tallyhour backup", extension: "json" }`.
  - `SavePicker::pick(&self, file_name: String, filter: FileFilter)`, changed from `format: ExportFormat`. `export_file` passes `request.format.into()`.
  - `OpenPicker<R: Runtime>::new(app).pick(&self, filter: FileFilter) -> Result<Option<PathBuf>, AppError>` (async). It uses `spawn_blocking` and `blocking_pick_file`, the `SavePicker` pattern.
  - `SaveTarget::resolve(picked: PathBuf, extension: &str) -> Result<PathBuf, AppError>`:
    - plan 5's `with_extension` and `refuse_unconfirmed_overwrite`, moved here unchanged and generalised to any extension;
    - `ExportService::save_if_picked` now calls it, and the private copies are deleted.
  - `PickedFile { pub name: String, pub bytes: Vec<u8> }`.
  - `PickedFileReader::read(path: &Path, max_bytes: u64) -> Result<PickedFile, AppError>`:
    - checks `metadata().len()` first; over the cap is `InvalidInput("That file is too large (over {max_bytes / 1_048_576} MB)")`;
    - read errors are `Io`.
    - Constants: `IMPORT_MAX_BYTES = 50 * 1_048_576`, `RESTORE_MAX_BYTES = 100 * 1_048_576`, `BYTES_PER_MB = 1_048_576`.
  - `Staging<T>` (`Default`):
    - `put(&self, value: T)`;
    - `with<R>(&self, f: impl FnOnce(&T) -> Result<R, AppError>) -> Result<R, AppError>`. It holds its own lock while `f` runs, and an empty slot is `InvalidInput("Pick the file again")`;
    - `clear(&self)`.
    - Lock order is always staging, then the database. Nothing takes them the other way round.
  - `PendingFiles { pub import: Staging<PickedFile> }` (`Default`), managed in `AppBuilder::setup`. Task 9 adds the `restore` field.
  - Test support: `Ipc::open` also manages `PendingFiles::default()`. `_app` is renamed `app`, and `Ipc::pending(&self) -> tauri::State<'_, PendingFiles>` is added. Keep plan 7's `IdleInbox`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/picked_files.rs
#[test]
fn save_target_adds_the_extension_and_never_overwrites_unseen_files() {
    let dir = tempdir();
    assert_eq!(SaveTarget::resolve(dir.path().join("mine"), "json").unwrap(), dir.path().join("mine.json"));
    assert_eq!(SaveTarget::resolve(dir.path().join("x.JSON"), "json").unwrap(), dir.path().join("x.JSON"));
    std::fs::write(dir.path().join("taken.json"), "{}").unwrap();
    assert_eq!(SaveTarget::resolve(dir.path().join("taken"), "json"), Err(AppError::InvalidInput("taken.json already exists".into())));
}
#[test]
fn reads_a_picked_file_under_the_cap() {
    let dir = tempdir(); let path = dir.path().join("report.csv");
    std::fs::write(&path, vec![b'a'; 1_048_577]).unwrap();
    assert_eq!(PickedFileReader::read(&path, 1_048_576), Err(AppError::InvalidInput("That file is too large (over 1 MB)".into())));
    let file = PickedFileReader::read(&path, 2 * 1_048_576).unwrap();
    assert_eq!((file.name.as_str(), file.bytes.len()), ("report.csv", 1_048_577));
}
#[test]
fn staging_holds_one_value_until_cleared() {
    let staging = Staging::<u32>::default();
    assert_eq!(staging.with(|v| Ok(*v)), Err(AppError::InvalidInput("Pick the file again".into())));
    staging.put(7); assert_eq!(staging.with(|v| Ok(*v + 1)), Ok(8));
    staging.clear(); assert!(staging.with(|v| Ok(*v)).is_err());
}
#[test]
fn the_webview_has_no_file_permissions() {
    let caps: serde_json::Value = serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
    assert_eq!(caps["permissions"], serde_json::json!(["core:default"]));
}
```

- [ ] **Step 2: Run it.** `free -m`, then `cargo test -p tallyhour --test picked_files -- --test-threads=1`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, constants, `OpenPicker`, `SaveTarget` (moved out of `ExportService`), `PickedFileReader`, `Staging`, `PendingFiles`, the `SavePicker` signature, the `AppBuilder` manage call and the `Ipc` support.
- [ ] **Step 4: Run it again, then `--test export_service` and `--test ipc`, one at a time.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): open picker, shared save target, capped reads and staging"`

---

### Task 8: Clockify import service, views and commands (app)

**Files:**
- Modify: `src-tauri/src/{constants/mod.rs,errors/app_error.rs,types/mod.rs,views/mod.rs,services/mod.rs,services/project_palette.rs,commands/mod.rs,app/command_registry.rs}`, `src-tauri/tests/{ipc.rs,support/mod.rs}` (`clockify_csv`, fixture consts `US`/`AMBIGUOUS`/`MIXED`)
- Create: `src-tauri/src/types/{figure_row,import_preview,import_done}.rs`, `src-tauri/src/services/import_service.rs`, `src-tauri/src/views/import_mapper.rs`, `src-tauri/src/commands/imports.rs`, generated `ui/src/types/generated/{DateOrder,FigureRow,ImportPreview,ImportDone}.ts`
- Test: `src-tauri/tests/import_service.rs` (new), `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Tasks 1–4 and 7.
- Produces:
  - TS types (`#[ts(export)]`):
    ```rust
    pub struct FigureRow { pub label: String, pub value: String }
    pub struct ImportPreview { pub file_name: String, pub date_order: Option<DateOrder>, pub order_sample: Option<String>,
        pub figures: Vec<FigureRow>, pub new_projects: Vec<String>, pub new_tags: Vec<String>,
        pub skipped_lines: Vec<String>, pub skipped_more: u32, pub import_label: String, pub can_import: bool }
    pub struct ImportDone { pub entries: u32, pub message: String }
    ```
  - `From<ClockifyError> for AppError` maps to `InvalidInput(error.to_string())`. `StoreError::InvalidBackup(m)` maps to `InvalidInput(m)`.
  - `ProjectPalette::next_n(db, n: usize) -> Result<Vec<&'static str>, AppError>`: `PROJECT_PALETTE[(count + i) % 8]`. `next` becomes `next_n(db, 1)` and takes its first element.
  - `ImportService<'a>::new(db: &'a Database, zone: &'a dyn LocalZone)`:
    - `preview(&self, file: &PickedFile, order: Option<DateOrder>) -> Result<ImportPreview, AppError>`:
      - the effective order is the detected `Known` order, which wins over `order`; for an ambiguous file it is `order`, or none;
      - with no order, it returns the "ask" preview: `date_order: None`, `order_sample` = the first non-empty `start_date`, no figures, `import_label: "Import"`, `can_import: false`.
    - `commit(&self, file: &PickedFile, order: Option<DateOrder>) -> Result<ImportDone, AppError>`:
      - no effective order is `InvalidInput("Pick the date order first")`;
      - no planned entries is `InvalidInput("Nothing new to import")`;
      - otherwise `ImportRepo::apply(plan, ProjectPalette::next_n(db, plan.new_projects.len()))`.
    - Both build the plan the same way, in one private method:
      1. `ClockifyTable::read`;
      2. `DateOrderDetector::detect`;
      3. `ClockifyRows::read`;
      4. `EntryRepo::keys_between(utc_range)`;
      5. the catalog with archived projects;
      6. `ImportPlanner::plan`.
  - `ImportMapper` (in `views/import_mapper.rs`):
    - `preview(file_name: &str, order: DateOrder, plan: &ImportPlan) -> ImportPreview`;
    - `asking(file_name: &str, sample: Option<String>) -> ImportPreview`;
    - `done(counts: &ImportCounts) -> ImportDone`.
    - All copy follows Global Constraints. Constants go in the `// Import and backup` section, including `IMPORT_SKIPPED_SHOWN = 20`.
  - Commands (`commands/imports.rs`). The picker and the reader run without the database lock, as plan 5's `export_file` does.
    - `import_clockify_pick<R: Runtime>(app, state, pending) -> Result<Option<ImportPreview>, AppError>` (async):
      1. `OpenPicker::pick(CLOCKIFY_FILTER)`; a cancel gives `None`;
      2. `PickedFileReader::read(path, IMPORT_MAX_BYTES)`, then `pending.import.put`;
      3. `pending.import.with(|f| state.with_db(|db| ImportService::new(db, &SystemZone).preview(f, None)))`.
      - If the preview fails, the staging is cleared and the error returned.
    - `import_clockify_preview(state, pending, date_order: DateOrder) -> Result<ImportPreview, AppError>`.
    - `import_clockify_commit(state, pending, date_order: Option<DateOrder>) -> Result<ImportDone, AppError>`: clears staging on success.
    - `import_clockify_cancel(pending)`: clears staging.
    - All four are registered in `CommandRegistry`.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/import_service.rs — zone = FixedOffsetZone::new(0)
const US: &[u8] = include_bytes!("../../crates/tallyhour-core/tests/fixtures/clockify/us_12h_bom.csv");
fn file(bytes: &[u8]) -> PickedFile { PickedFile { name: "report.csv".into(), bytes: bytes.to_vec() } }
fn figures(p: &ImportPreview) -> Vec<(&str, &str)> { p.figures.iter().map(|f| (f.label.as_str(), f.value.as_str())).collect() }
fn figure<'a>(p: &'a ImportPreview, label: &str) -> &'a str { &p.figures.iter().find(|f| f.label == label).unwrap().value }

#[test]
fn previews_a_detected_file() {
    let db = migrated(); let p = ImportService::new(&db, &UTC).preview(&file(US), None).unwrap();
    assert_eq!(p.date_order, Some(DateOrder::MonthFirst));
    assert_eq!(figures(&p), vec![("Format", "MM/DD/YYYY · 12-hour"), ("Rows in the file", "3"), ("Dates", "Nov 3 – Nov 13, 2026"),
        ("New entries", "2"), ("Already in Tallyhour", "0"), ("Skipped", "1"), ("New projects", "1"), ("New tags", "2")]);
    assert_eq!((p.new_projects.clone(), p.new_tags.clone()), (vec!["Platform API".to_string()], vec!["backend".to_string(), "api".to_string()]));
    assert_eq!((p.skipped_lines.clone(), p.skipped_more), (vec!["Line 5: the end is not after the start".to_string()], 0));
    assert_eq!((p.import_label.as_str(), p.can_import), ("Import 2 entries", true));
}
#[test]
fn an_ambiguous_file_asks_before_anything_else() {
    let db = migrated(); let service = ImportService::new(&db, &UTC); let ambiguous = file(AMBIGUOUS);
    let asked = service.preview(&ambiguous, None).unwrap();
    assert_eq!((asked.date_order, asked.order_sample.as_deref(), asked.figures.len(), asked.can_import, asked.import_label.as_str()), (None, Some("03/04/2026"), 0, false, "Import"));
    assert_eq!(service.commit(&ambiguous, None), Err(AppError::InvalidInput("Pick the date order first".into())));
    let picked = service.preview(&ambiguous, Some(DateOrder::DayFirst)).unwrap();
    assert_eq!((picked.date_order, figures(&picked)[0]), (Some(DateOrder::DayFirst), ("Format", "DD/MM/YYYY · 24-hour")));
}
#[test]
fn commits_once_and_a_second_import_finds_nothing_new() {
    let db = migrated(); let service = ImportService::new(&db, &UTC);
    assert_eq!(service.commit(&file(US), None).unwrap(), ImportDone { entries: 2, message: "Imported 2 entries from Clockify · 1 new project · 2 new tags".into() });
    assert_eq!(ProjectRepo::new(&db).list(true).unwrap()[0].color, "#4C8DFF");
    let again = service.preview(&file(US), None).unwrap();
    assert_eq!((figure(&again, "New entries"), figure(&again, "Already in Tallyhour")), ("0", "2"));
    assert!(again.figures.iter().all(|f| f.label != "Dates")); // nothing importable
    assert_eq!((again.import_label.as_str(), again.can_import), ("Nothing new to import", false));
    assert_eq!(service.commit(&file(US), None), Err(AppError::InvalidInput("Nothing new to import".into())));
}
#[test]
fn refuses_bad_files_and_caps_the_skip_list() {
    let db = migrated(); let service = ImportService::new(&db, &UTC);
    assert_eq!(service.preview(&file(MIXED), None), Err(AppError::InvalidInput("The dates in this file use more than one order".into())));
    let bad_rows: Vec<String> = (0..25).map(|_| ",x,,Yes,11/13/2026,99:00,11/13/2026,10:00".to_string()).collect(); // 13 -> month first
    let p = service.preview(&file(&csv(&bad_rows)), None).unwrap();
    assert_eq!((p.skipped_lines.len(), p.skipped_more, p.skipped_lines[0].as_str()), (20, 5, "Line 2: unreadable time"));
}

// tests/ipc.rs
#[test]
fn import_commands_preview_commit_and_cancel() {
    let dir = tempdir(); let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    ipc.pending().import.put(PickedFile { name: "a.csv".into(), bytes: AMBIGUOUS.to_vec() });
    let preview: ImportPreview = ipc.call("import_clockify_preview", json!({ "date_order": "day_first" }));
    assert!(preview.can_import);
    let done: ImportDone = ipc.call("import_clockify_commit", json!({ "date_order": "day_first" }));
    assert_eq!(done.entries, 2);
    assert_eq!(ipc.call_error("import_clockify_commit", json!({ "date_order": null })).message, "Pick the file again");
    let _: () = ipc.call("import_clockify_cancel", json!({}));
}
```

`csv(rows)` is the core test helper, copied into `tests/support/mod.rs` as `clockify_csv`. Paths to the shared fixtures are `const`s in `tests/support/mod.rs`, so `AMBIGUOUS` and `MIXED` are defined once.
- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test import_service -- --test-threads=1`, then `--test ipc`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, error mapping, `next_n`, `ImportService`, `ImportMapper`, the commands and their registration. Then run `pnpm types` and commit the generated files.
- [ ] **Step 4: Run them again, one at a time, plus `--test catalog_service`** (the `ProjectPalette::next` refactor). Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): Clockify import preview and commit commands"`

---

### Task 9: Backup and restore services and commands (app)

**Files:**
- Modify: `src-tauri/src/{constants/mod.rs,types/mod.rs,views/mod.rs,services/mod.rs,commands/mod.rs,app/command_registry.rs}`, `src-tauri/src/app/pending_files.rs` (`+ pub restore: Staging<StagedBackup>`), `src-tauri/tests/{ipc.rs,support/mod.rs}`
- Create: `src-tauri/src/types/{staged_backup,restore_preview,restore_done}.rs`, `src-tauri/src/services/{backup_service,restore_service,safety_copy_name}.rs`, `src-tauri/src/views/restore_mapper.rs`, `src-tauri/src/commands/backups.rs`, generated `ui/src/types/generated/{RestorePreview,RestoreDone}.ts`
- Test: `src-tauri/tests/backup_service.rs` (new), `src-tauri/tests/ipc.rs`

**Interfaces:**
- Consumes: Tasks 5–7; `FigureRow` (Task 8); `ExportSaved`; `DateLabels`, `Period::label`, `MoneyFormat::group_thousands`.
- Produces:
  - `StagedBackup { pub file_name: String, pub doc: BackupDocument }`.
  - TS types:
    - `RestorePreview { file_name: String, figures: Vec<FigureRow>, warning: String }`;
    - `RestoreDone { safety_copy: String, message: String }`.
  - `BackupService<'a>::new(db)`:
    - `file_name(today: NaiveDate) -> String` (static): `tallyhour-backup-YYYY-MM-DD.json`;
    - `save_if_picked(&self, picked: Option<PathBuf>, now_ms: i64) -> Result<Option<ExportSaved>, AppError>`. It runs `SaveTarget::resolve(path, "json")`, then `BackupReader::snapshot`, then `BackupJson::to_bytes`, then `fs::write`.
  - `RestoreService<'a>::new(db, zone: &'a dyn LocalZone)`:
    - `read(file: PickedFile) -> Result<StagedBackup, AppError>` (static, `BackupJson::parse`);
    - `preview(&self, staged: &StagedBackup) -> Result<RestorePreview, AppError>`: figures from the document, `EntryRepo::count` for the warning;
    - `confirm(&self, staged: &StagedBackup, db_path: &Path, local_now: NaiveDateTime) -> Result<RestoreDone, AppError>`:
      1. `SafetyCopy::write(db, SafetyCopyName::beside(db_path, local_now))`. Any error is returned, and nothing is replaced.
      2. `Restorer::replace_all`.
  - `SafetyCopyName::beside(db_path: &Path, local: NaiveDateTime) -> PathBuf`: `<dir>/tallyhour-before-restore-%Y-%m-%d_%H%M%S.db`.
  - `RestoreMapper::{preview(staged, current_entries: i64, zone) -> RestorePreview, done(copy_name: &str) -> RestoreDone}`:
    - `Backup made` is `DateLabels::full_date` + `" "` + `HH:MM` of `created_at_utc_ms` in the zone;
    - `Dates` is the `Period { start, end }.label()` of the local start dates of the entries.
  - Commands (`commands/backups.rs`):
    - `backup_save<R>(app, state) -> Result<Option<ExportSaved>, AppError>` (async):
      - `SavePicker::pick(BackupService::file_name(Now::system().today), BACKUP_FILTER)`;
      - then `with_db` → `save_if_picked(picked, Clock::now_ms())`.
    - `restore_pick<R>(app, state, pending) -> Result<Option<RestorePreview>, AppError>` (async):
      - `OpenPicker::pick(BACKUP_FILTER)`, then `PickedFileReader::read(path, RESTORE_MAX_BYTES)`;
      - then `RestoreService::read`, `pending.restore.put`, and `preview`.
    - `restore_confirm(state, pending) -> Result<RestoreDone, AppError>`:
      - `pending.restore.with(|s| state.with_db(|db| RestoreService::new(db, &SystemZone).confirm(s, state.db_path(), Local::now().naive_local())))`;
      - clears staging whether it succeeds or fails, because a failed restore is never retried with the same file.
    - `restore_cancel(pending)`.
    - All four are registered.

- [ ] **Step 1: Write the failing tests.**

```rust
// tests/backup_service.rs — zone UTC; `rich_store(dir)` opens a file database in `dir` and fills it like the store's `rich`
#[test]
fn backs_up_to_the_picked_path_as_json() {
    let dir = tempdir(); let db = migrated(); rich(&db);
    assert_eq!(BackupService::file_name(d(2026, 12, 13)), "tallyhour-backup-2026-12-13.json");
    assert_eq!(BackupService::new(&db).save_if_picked(None, 0), Ok(None));
    let saved = BackupService::new(&db).save_if_picked(Some(dir.path().join("mine")), 0).unwrap().unwrap();
    assert_eq!(saved.file_name, "mine.json");
    assert_eq!(BackupJson::parse(&std::fs::read(dir.path().join("mine.json")).unwrap()).unwrap().entries.len(), 2);
}
#[test]
fn previews_what_the_backup_holds_and_what_it_replaces() {
    let db = migrated(); rich(&db);
    let staged = RestoreService::read(PickedFile { name: "b.json".into(), bytes: backup_bytes(&db, utc(2026, 12, 13, 10, 15)) }).unwrap();
    let p = RestoreService::new(&db, &UTC).preview(&staged).unwrap();
    assert_eq!(figures(&p.figures), vec![("Backup made", "Dec 13, 2026 10:15"), ("Entries", "2"), ("Projects", "2"), ("Tags", "2"),
        ("Months with different hours", "1"), ("Dates", "Nov 2 – Dec 13, 2026"), ("Running timer", "Yes")]);
    assert_eq!(p.warning, "Restoring replaces all data in Tallyhour, including 2 entries now. The current database is copied next to it first.");
    assert_eq!(RestoreService::read(PickedFile { name: "x.json".into(), bytes: b"{}".to_vec() }).unwrap_err(),
        AppError::InvalidInput("This file is not a Tallyhour backup".into()));
}
#[test]
fn confirm_writes_the_safety_copy_then_replaces() {
    let dir = tempdir(); let (db, db_path) = rich_store(&dir);
    let staged = staged_empty_backup(); // a valid document with no rows
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    let done = RestoreService::new(&db, &UTC).confirm(&staged, &db_path, now).unwrap();
    assert_eq!(done.safety_copy, "tallyhour-before-restore-2026-12-13_101500.db");
    assert_eq!(done.message, "Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db");
    assert!(dir.path().join(&done.safety_copy).exists());
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 0);
}
#[test]
fn no_safety_copy_means_no_restore() {
    let dir = tempdir(); let (db, db_path) = rich_store(&dir);
    let now = d(2026, 12, 13).and_hms_opt(10, 15, 0).unwrap();
    std::fs::write(dir.path().join("tallyhour-before-restore-2026-12-13_101500.db"), b"taken").unwrap();
    assert!(RestoreService::new(&db, &UTC).confirm(&staged_empty_backup(), &db_path, now).is_err());
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 2);
}

// tests/ipc.rs
#[test]
fn restore_commands_confirm_and_cancel() {
    let dir = tempdir(); let ipc = Ipc::open(&AppPaths::resolve(dir.path(), None));
    ipc.pending().restore.put(staged_empty_backup());
    let done: RestoreDone = ipc.call("restore_confirm", json!({}));
    assert!(dir.path().join("tallyhour").join(&done.safety_copy).exists()); // AppPaths::resolve(dir, None) -> dir/tallyhour/
    assert_eq!(ipc.call_error("restore_confirm", json!({})).message, "Pick the file again");
    let _: () = ipc.call("restore_cancel", json!({}));
}
```

Support helpers (`tests/support/mod.rs`):
- `rich(db)` mirrors the store's helper with the same rows and dates (Task 5);
- `rich_store(dir)` is a migrated file database at `dir/tallyhour.db` filled by `rich`, returned with its path;
- `backup_bytes(db, now_ms)` is `BackupJson::to_bytes(&BackupReader::new(db).snapshot(now_ms))`;
- `staged_empty_backup()` is the snapshot of a fresh migrated database, wrapped in `StagedBackup`;
- `figures(&[FigureRow]) -> Vec<(&str, &str)>`;
- `UTC` is `FixedOffsetZone::new(0)`.
- [ ] **Step 2: Run them, one at a time.** `cargo test -p tallyhour --test backup_service -- --test-threads=1`, then `--test ipc`. Expected: FAIL.
- [ ] **Step 3: Implement** the types, services, mapper, commands and registration. Run `pnpm types`.
- [ ] **Step 4: Run them again, one at a time.** Expected: PASS. Then `cargo clippy -p tallyhour --all-targets -- -D warnings`.
- [ ] **Step 5: Commit.** `git commit -m "feat(app): JSON backup, restore preview and safe restore commands"`

---

### Task 10: UI bridge and the data stores

**Files:**
- Create: `ui/src/services/{ImportService,BackupService}.ts`, `ui/src/stores/{ImportStore,BackupStore,DataSync}.ts`, `ui/src/types/data.ts`, `ui/src/constants/data.ts`, `ui/src/test/DataFixture.ts`, `ui/src/stores/__tests__/support/{FakeImportApi,FakeBackupApi}.ts`
- Modify: `ui/src/constants/commands.ts`, `ui/src/types/api.ts`
- Test: `ui/src/services/__tests__/{ImportService,BackupService}.test.ts`, `ui/src/stores/__tests__/{ImportStore,BackupStore,DataSync}.test.ts` (all new)

**Interfaces:**
- Consumes: the generated types of Tasks 8–9; `ErrorReporter`; `ToastStore`; `MESSAGES.exportSaved`; `Loadable`.
- Produces:
  - `COMMANDS` adds:
    - `importClockifyPick: "import_clockify_pick"`, `importClockifyPreview`, `importClockifyCommit`, `importClockifyCancel`;
    - `backupSave: "backup_save"`, `restorePick`, `restoreConfirm`, `restoreCancel`.
    - Each value is the snake_case command name.
  - `types/api.ts`:
    ```ts
    export interface ImportApi { pick(): Promise<ImportPreview | null>; preview(order: DateOrder): Promise<ImportPreview>;
      commit(order: DateOrder | null): Promise<ImportDone>; cancel(): Promise<void> }
    export interface BackupApi { save(): Promise<ExportSaved | null>; pickRestore(): Promise<RestorePreview | null>;
      confirmRestore(): Promise<RestoreDone>; cancelRestore(): Promise<void> }
    ```
    The services send `{ date_order }` for preview and commit, and `{}` otherwise.
  - `types/data.ts`: `OrderOption = { value: DateOrder; label: string }`.
  - `constants/data.ts`:
    - `ORDER_OPTIONS: OrderOption[]` = Day first (`day_first`), then Month first (`month_first`);
    - `DATA_TEXT = { importTitle, orderQuestion, orderSample(date), orderWaiting, newProjects, newTags, skippedRows, more(n), cancel, restoreTitle, replaceAll }`, with the exact copy of Global Constraints.
  - **`ImportStore(api: ImportApi, toasts: ToastStore, onimported: () => void)`:**
    - `preview: Readable<ImportPreview | null>`; `busy: Readable<boolean>`;
    - `pick()`: no-op while busy; busy while the call runs; a result is shown; `null` means nothing happens;
    - `chooseOrder(order: DateOrder)`: `api.preview(order)` replaces the preview;
    - `confirm()`: no-op unless `preview.can_import` and not busy. It calls `api.commit(preview.date_order)`. On success: toast `done.message`, clear the preview, call `onimported()`. On failure: toast through `ErrorReporter`, keep the preview open, do not call `onimported`;
    - `cancel()`: clear the preview, then `api.cancel()` through `ErrorReporter`.
  - **`BackupStore(api: BackupApi, toasts: ToastStore, onrestored: () => void)`:**
    - `restore: Readable<RestorePreview | null>`; `busy: Readable<boolean>`;
    - `save()`: busy guard; a result toasts `MESSAGES.exportSaved(saved.file_name)`;
    - `pickRestore()`: busy guard; sets `restore`;
    - `confirmRestore()`: busy guard. On success: toast `done.message`, clear, `onrestored()`. On failure: toast, clear, and call no backend (Rust already cleared its staging);
    - `cancelRestore()`: clear, then `api.cancelRestore()`.
  - **`DataSync(parts: Loadable[], onloaded: () => void)`**: `refresh(): Promise<void>` awaits every `load()` together, then calls `onloaded()` once.
  - `DataFixture`:
    - `importPreview(patch?)`: the Task 8 US preview values;
    - `askingPreview()`: `date_order: null`, sample `03/04/2026`, `import_label: "Import"`, `can_import: false`;
    - `restorePreview()`: the Task 9 values;
    - `importDone()` and `restoreDone()`.
  - The fakes have one `vi.fn` per method, resolving to the fixtures.

- [ ] **Step 1: Write the failing tests.**

```ts
// ImportService.test.ts (IpcRecorder)
it("invokes the import commands", async () => {
  const calls = IpcRecorder.start(null); const s = new ImportService();
  await s.pick(); await s.preview("day_first"); await s.commit(null); await s.cancel();
  expect(calls).toEqual([["import_clockify_pick", {}], ["import_clockify_preview", { date_order: "day_first" }],
    ["import_clockify_commit", { date_order: null }], ["import_clockify_cancel", {}]]);
});
// BackupService.test.ts — same shape: backup_save, restore_pick, restore_confirm, restore_cancel, all with {}

// ImportStore.test.ts
it("picks, previews and commits once", async () => {
  await store.pick(); expect(get(store.preview)?.import_label).toBe("Import 2 entries");
  await store.confirm();
  expect(api.commit).toHaveBeenCalledWith("month_first");
  expect(get(toasts.current)?.text).toBe("Imported 2 entries from Clockify · 1 new project · 2 new tags");
  expect(get(store.preview)).toBeNull(); expect(onimported).toHaveBeenCalledTimes(1);
});
it("asks for the order and cannot confirm before it", async () => {
  api.pick.mockResolvedValue(DataFixture.askingPreview()); await store.pick();
  await store.confirm(); expect(api.commit).not.toHaveBeenCalled();
  await store.chooseOrder("day_first"); expect(api.preview).toHaveBeenCalledWith("day_first");
});
it("a cancelled dialog and a second click open nothing", async () => {
  let release!: (v: ImportPreview | null) => void; api.pick.mockImplementationOnce(() => new Promise((r) => (release = r)));
  const first = store.pick(); await store.pick(); release(null); await first;
  expect(api.pick).toHaveBeenCalledTimes(1); expect(get(store.preview)).toBeNull(); expect(get(toasts.current)).toBeNull();
});
it("a failed commit keeps the preview and toasts", async () => {
  await store.pick(); api.commit.mockRejectedValue({ code: "invalid_input", message: "Nothing new to import" });
  await store.confirm();
  expect(get(toasts.current)?.text).toBe("Nothing new to import"); expect(get(store.preview)).not.toBeNull(); expect(onimported).not.toHaveBeenCalled();
});
it("cancel clears the preview and the staged file", async () => {
  await store.pick(); await store.cancel(); expect(get(store.preview)).toBeNull(); expect(api.cancel).toHaveBeenCalledTimes(1);
});

// BackupStore.test.ts
it("saves a backup and toasts its name", async () => {
  api.save.mockResolvedValue({ file_name: "tallyhour-backup-2026-12-13.json", path: "/home/u/tallyhour-backup-2026-12-13.json" });
  await store.save(); expect(get(toasts.current)?.text).toBe("Saved tallyhour-backup-2026-12-13.json");
});
it("restores after confirm and reloads everything", async () => {
  await store.pickRestore(); expect(get(store.restore)?.warning).toContain("replaces all data");
  await store.confirmRestore();
  expect(get(toasts.current)?.text).toBe("Backup restored. The old data was saved as tallyhour-before-restore-2026-12-13_101500.db");
  expect(get(store.restore)).toBeNull(); expect(onrestored).toHaveBeenCalledTimes(1);
});
it("a refused restore closes with the reason and reloads nothing", async () => {
  await store.pickRestore(); api.confirmRestore.mockRejectedValue({ code: "invalid_input", message: "This backup is damaged, so nothing was restored" });
  await store.confirmRestore();
  expect(get(toasts.current)?.text).toBe("This backup is damaged, so nothing was restored");
  expect(get(store.restore)).toBeNull(); expect(onrestored).not.toHaveBeenCalled();
});

// DataSync.test.ts
it("reloads every part, then the views", async () => {
  const order: string[] = []; const part = (name: string) => ({ load: vi.fn(async () => { await Promise.resolve(); order.push(name); }) });
  await new DataSync([part("catalog"), part("settings")], () => order.push("views")).refresh();
  expect(order).toEqual(["catalog", "settings", "views"]);
});
```

- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** the constants, types, services, stores, fixture and fakes.
- [ ] **Step 4: Run them again, one at a time, plus `TauriBridge.test.ts`.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): import, backup and restore bridge and stores"`

---

### Task 11: Data card, import and restore dialogs, and App wiring

**Files:**
- Create: `ui/src/screens/settings/{ImportDialog,RestoreDialog,FigureList}.svelte`
- Modify: `ui/src/components/Segmented.svelte`, `ui/src/screens/settings/{DataCard,SettingsScreen}.svelte`, `ui/src/constants/settings.ts` (`dataNote`), `ui/src/App.svelte`
- Test: `ui/src/screens/settings/__tests__/{ImportDialog,RestoreDialog}.test.ts` (new), `ui/src/components/__tests__/Segmented.test.ts`, `ui/src/screens/settings/__tests__/SettingsScreen.test.ts`, `ui/src/__tests__/App.test.ts`

**Interfaces:**
- Consumes: Task 10; `Dialog`, `Button`, `Segmented`.
- Produces:
  - **`Segmented`**: `value: T | null`. With `null`, no option is pressed.
  - **`DataCard`** `{ path: string; busy: boolean; onimport: () => void; onbackup: () => void; onrestore: () => void }`:
    - the three buttons are enabled unless `busy`;
    - the note is the mockup line;
    - the layout is unchanged.
  - **`ImportDialog`** `{ store: ImportStore }`: a `Dialog` with `open={$preview !== null}`, `title="Import from Clockify"`, `maxWidth="560px"` and `onclose` → `store.cancel()`. Inside, in order:
    1. the file name (`mono`, 12px, muted);
    2. when `date_order` is null: `.lbl` question, the sample line, `Segmented` with `ORDER_OPTIONS`, `value={null}`, `onchange` → `store.chooseOrder`, `ariaLabel` = the question, and the waiting line (muted);
    3. otherwise the figures as a two-column grid: label muted 13px; value 13px `mono`, right-aligned; row gap 6px;
    4. `New projects` and `New tags` (`.lbl` and the names joined with `, `), each only when non-empty;
    5. `Skipped rows`: a `ul` of `skipped_lines` (mono 12px, `max-height: 140px`, scrolling), then `DATA_TEXT.more(skipped_more)` when it is above 0;
    6. the button row as in `ProjectDialog.svelte`: `Cancel` → `store.cancel()`, and the primary `import_label`, disabled unless `can_import && !$busy` → `store.confirm()`.
  - **`RestoreDialog`** `{ store: BackupStore }`: a `Dialog` with `open={$restore !== null}`, `title="Restore from backup"`, `maxWidth="520px"` and `onclose` → `cancelRestore()`. Inside: the file name, the figures grid (same markup and styles as `ImportDialog`), the `warning` paragraph (13px), and the buttons `Cancel` and `Replace all data` (`variant="stop"`, disabled while busy).
    - The figures grid is markup shared by both dialogs. Make it a small `FigureList.svelte` (`{ figures: FigureRow[] }`) in `screens/settings/` instead of writing it twice.
  - **`SettingsScreen`** `+ imports: ImportStore; backups: BackupStore`:
    - passes `busy={$importBusy || $backupBusy}` and the three callbacks (`imports.pick()`, `backups.save()`, `backups.pickRestore()`) to `DataCard`;
    - renders `<ImportDialog store={imports} />` and `<RestoreDialog store={backups} />`;
    - keeps plan 7's `onpreviewidle`.
  - **`App.svelte`**:
    - `const imports = new ImportStore(new ImportService(), toasts, () => void sync.refresh())`, where `sync` is the `CatalogSync` that already ends in `views.reload()`;
    - `const dataSync = new DataSync([catalog, trackerStore, settingsStore, overridesStore, theme], () => views.reload())`;
    - `const backups = new BackupStore(new BackupService(), toasts, () => void dataSync.refresh())`;
    - the Settings snippet passes `{imports} {backups}`.

- [ ] **Step 1: Write the failing tests.**

```ts
// Segmented.test.ts
it("shows no choice for a null value", () => {
  const { getAllByRole } = render(Segmented, { options: ORDER_OPTIONS, value: null, onchange: vi.fn(), ariaLabel: "Order" });
  expect(getAllByRole("button").every((b) => b.getAttribute("aria-pressed") === "false")).toBe(true);
});
// ImportDialog.test.ts — store = new ImportStore(FakeImportApi, toasts, onimported)
it("asks for the date order before showing figures", async () => {
  api.pick.mockResolvedValue(DataFixture.askingPreview()); await store.pick(); await tick();
  expect(getByRole("dialog", { name: "Import from Clockify" })).toBeInTheDocument();
  expect(getByText("The first date in the file is 03/04/2026.")).toBeInTheDocument();
  expect(getByRole("button", { name: "Import" })).toBeDisabled();
  await user.click(getByRole("button", { name: "Day first (31/12)" })); expect(api.preview).toHaveBeenCalledWith("day_first");
});
it("shows the dry run and imports", async () => {
  api.pick.mockResolvedValue(DataFixture.importPreview({ skipped_lines: ["Line 5: the end is not after the start"], skipped_more: 5 }));
  await store.pick(); await tick();
  expect(getByText("MM/DD/YYYY · 12-hour")).toBeInTheDocument(); expect(getByText("backend, api")).toBeInTheDocument();
  expect(getByText("Line 5: the end is not after the start")).toBeInTheDocument(); expect(getByText("… and 5 more")).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Import 2 entries" })); expect(api.commit).toHaveBeenCalledWith("month_first");
});
it("Escape cancels and clears the staged file", async () => {
  await store.pick(); await tick(); await user.keyboard("{Escape}");
  expect(api.cancel).toHaveBeenCalledTimes(1); expect(queryByRole("dialog")).toBeNull();
});
// RestoreDialog.test.ts
it("shows what the backup holds and replaces only on confirm", async () => {
  await store.pickRestore(); await tick();
  expect(getByText("Dec 13, 2026 10:15")).toBeInTheDocument(); expect(getByText(/replaces all data/)).toBeInTheDocument();
  await user.click(getByRole("button", { name: "Cancel" })); expect(api.cancelRestore).toHaveBeenCalled(); expect(api.confirmRestore).not.toHaveBeenCalled();
  await store.pickRestore(); await tick(); await user.click(getByRole("button", { name: "Replace all data" }));
  expect(api.confirmRestore).toHaveBeenCalledTimes(1);
});
// SettingsScreen.test.ts (render helper gains imports/backups built on the fakes)
it("the data buttons are live", async () => {
  await user.click(getByRole("button", { name: "Back up (JSON)" })); expect(backupApi.save).toHaveBeenCalled();
  await user.click(getByRole("button", { name: "Import from Clockify (CSV)…" })); expect(importApi.pick).toHaveBeenCalled();
  expect(getByText("Import reads Clockify's Detailed report CSV and creates missing projects and tags.")).toBeInTheDocument();
});
// App.test.ts — mockIPC replies: import_clockify_pick -> DataFixture.importPreview(), import_clockify_commit -> DataFixture.importDone()
it("an import reloads the tracker and the catalog", async () => {
  const view = render(App); await user.click(view.getByRole("button", { name: "Settings" }));
  const importButton = await view.findByRole("button", { name: "Import from Clockify (CSV)…" }); // Settings loaded
  const [running, projects] = [count("get_running"), count("list_projects")];
  await user.click(importButton);
  await user.click(await view.findByRole("button", { name: "Import 2 entries" }));
  await waitFor(() => expect([count("get_running"), count("list_projects")]).toEqual([running + 1, projects + 1]));
});
it("a restore reloads settings and theme too", async () => {
  const view = render(App); await user.click(view.getByRole("button", { name: "Settings" }));
  const restoreButton = await view.findByRole("button", { name: "Restore from backup (JSON)…" }); // Settings loaded
  const [settings, theme] = [count("get_settings"), count("get_theme")];
  await user.click(restoreButton);
  await user.click(await view.findByRole("button", { name: "Replace all data" }));
  await waitFor(() => expect([count("get_settings"), count("get_theme")]).toEqual([settings + 1, theme + 1]));
});
```

In `App.test.ts`, `count(cmd)` is plan 7's helper: the number of recorded calls to `cmd`. Its `mockIPC` handler gains replies for:
- `import_clockify_pick` → `DataFixture.importPreview()`;
- `import_clockify_commit` → `DataFixture.importDone()`;
- `restore_pick` → `DataFixture.restorePreview()`;
- `restore_confirm` → `DataFixture.restoreDone()`.
- [ ] **Step 2: Run them, one at a time.** Expected: FAIL.
- [ ] **Step 3: Implement** `Segmented`, `FigureList`, `DataCard`, both dialogs, the `SettingsScreen` props and the `App` wiring.
- [ ] **Step 4: Run the five files again, one at a time, then `MonthOverrides.test.ts` and `ExportDialog.test.ts`** (other `Segmented` users). Expected: PASS. Then `pnpm check`. Expected: clean.
- [ ] **Step 5: Commit.** `git commit -m "feat(ui): Clockify import preview, backup and restore in Settings"`

---

### Task 12: Mock backend for import, backup and restore

**Files:**
- Create: `ui/src/dev/MockData.ts`
- Modify: `ui/src/dev/MockBackend.ts`, `ui/src/constants/mock.ts` (`MOCK_IMPORT`)
- Test: `ui/src/dev/__tests__/MockBackend.test.ts`

**Interfaces:**
- Consumes: `MockDb` (`insert`, `finished`, `running`, `projects`, `tags`), `MockCatalog.createProject`, `MOCK_EXPORT.downloads`, `MockError.invalid`.
- Produces:
  - `MockData(db, catalog, now)`. Class comment: "sanctioned Rust-authoritative duplicate (ruling F12)" of `ImportService`, `BackupService` and `RestoreService`. The mock reads no file. It stands in for a fixed sample: three entries on the last three weekdays, project `Clockify import`, tag `imported`, with dates that are ambiguous.
    - `pickImport(): ImportPreview`: the asking preview, `file_name: "clockify-detailed-report.csv"`, `order_sample` from `MOCK_IMPORT`.
    - `previewImport(order)`: figures in the Rust order and copy for the 3 sample entries. If they were already imported, `New entries` is `0` and the button says `Nothing new to import`.
    - `commitImport(order)`: inserts the entries, creating the project and tag when missing, and returns the Rust-style `ImportDone`. Throws `MockError.invalid("Pick the date order first")` when `order` is null, and `MockError.invalid("Nothing new to import")` when already imported.
    - `cancelImport()` and `cancelRestore()`: `null`.
    - `saveBackup(): ExportSaved`: `tallyhour-backup-<today>.json` in `MOCK_EXPORT.downloads`.
    - `pickRestore(): RestorePreview`: figures from the current `MockDb` counts, with the Rust warning.
    - `confirmRestore(): RestoreDone`: a safety copy name for now, and data unchanged.
  - `MockBackend` handlers for the 8 commands. Every handler returns a value or `null`, never `undefined`, as the "handles every command" test requires.

- [ ] **Step 1: Write the failing test.**

```ts
it("imports the sample once after the order is picked", () => {
  const backend = new MockBackend(() => NOW);
  const before = (backend.handle("list_recent", { days: 14 }) as RecentEntries).days.flatMap((d) => d.entries).length;
  expect((backend.handle("import_clockify_pick", {}) as ImportPreview).date_order).toBeNull();
  expect(() => backend.handle("import_clockify_commit", { date_order: null })).toThrow();
  const ready = backend.handle("import_clockify_preview", { date_order: "day_first" }) as ImportPreview;
  expect(ready.can_import).toBe(true); expect(ready.import_label).toBe("Import 3 entries");
  expect((backend.handle("import_clockify_commit", { date_order: "day_first" }) as ImportDone).entries).toBe(3);
  const after = (backend.handle("list_recent", { days: 14 }) as RecentEntries).days.flatMap((d) => d.entries).length;
  expect(after).toBe(before + 3);
  expect((backend.handle("import_clockify_preview", { date_order: "day_first" }) as ImportPreview).import_label).toBe("Nothing new to import");
  expect((backend.handle("restore_pick", {}) as RestorePreview).figures.find((f) => f.label === "Entries")?.value).toBeDefined();
});
```

  The existing "handles every command in COMMANDS" test must pass with the 8 new commands. Add `sampleArgs` for `import_clockify_preview` and `import_clockify_commit`.
- [ ] **Step 2: Run it.** `npx vitest run --config ui/vite.config.ts ui/src/dev/__tests__/MockBackend.test.ts --no-file-parallelism`. Expected: FAIL.
- [ ] **Step 3: Implement** `MockData`, the constants and the handlers.
- [ ] **Step 4: Run it again.** Expected: PASS.
- [ ] **Step 5: Commit.** `git commit -m "feat(dev): import, backup and restore in the mock backend"`

---

### Task 13: Visual check and final checks

**Files:**
- Modify: only what the check shows is off (styles, spacing, copy) in Task 11 files.
- Create: screenshots in `.superpowers/sdd/2026-12-13-tallyhour-08-import-backup/` (create the folder first).

- [ ] **Step 1: Check the bundle.** `pnpm vite build && grep -rl "MockBackend\|MockData" ui/dist`. Expected: no output.
- [ ] **Step 2: Do the visual check in a browser.**
  1. Start `pnpm vite:mock` in the background.
  2. With chrome-devtools, open `http://localhost:1430` at 1440×900, dark theme, and go to Settings. Open `docs/mockup/app.dc.html` in a second page and go to its Settings.
  3. Compare the Data card: 17px heading, Database label and mono path, the three buttons wrapping with an 8px gap, and the 12px muted note with the mockup text. The mockup's `Reset demo data` is intentionally absent (spec 10).
  4. Click `Import from Clockify (CSV)…`. The dialog asks for the order: the sample line, two unpressed segments, a disabled `Import`. Pick `Day first (31/12)`, and the figures grid, lists and `Import 3 entries` appear. Import, then check the toast and the new entries on the tracker and in Reports. Open Import again and pick the same order: `Nothing new to import`, disabled. Press Escape and the dialog closes.
  5. Click `Back up (JSON)`: the toast `Saved tallyhour-backup-<today>.json`.
  6. Click `Restore from backup (JSON)…`: the figures, the warning and the red `Replace all data`. Cancel, open it again, and confirm: the toast names the safety copy.
  7. Fix deviations and re-run the affected component tests, one file at a time.
  8. Save `data-card-dark.png`, `import-ask-dark.png`, `import-preview-dark.png`, `import-nothing-new-dark.png`, `restore-confirm-dark.png`, and `import-preview-light.png` (theme toggled).
  9. `list_network_requests`: nothing leaves `localhost`.
  10. Stop the dev server.
- [ ] **Step 3: Run the final checks, one at a time.** `pnpm lint`, `pnpm lint:rust`, `pnpm types:check`. Expected: all clean. No whole test suites locally.
- [ ] **Step 4: Commit** the visual fixes, if any: `git add -A && git commit -m "fix(ui): import and restore visual fixes"`. `.superpowers/sdd/` is git-ignored.
- [ ] **Step 5: Add the owner checks below to the ledger** with their status.

---

## Owner manual checks (cannot be automated here; list them in the run's final summary)

1. **A real Clockify export.**
   - In Clockify, Reports → Detailed → Export → CSV, for a month you also know from Clockify's Summary.
   - Import it (`TALLYHOUR_DATA_DIR=$(mktemp -d) pnpm tauri dev` first, then the real app).
   - The preview's format line matches your Clockify profile (date format and 12/24-hour), the Dates range is right, and the skipped rows, if any, make sense.
   - After the import, Reports for that month shows the same total hours as Clockify's Summary. Any difference should come only from rounding settings.
2. **Import the same file again:** `Nothing new to import`.
3. **Other Clockify formats,** if your account allows: switch the profile to DD/MM/YYYY and 24-hour (or the reverse), export again, and check detection. If a month has every date on day 12 or earlier, the order question appears.
4. **Time zone:** check one known entry's start time in the tracker against Clockify. If your Clockify profile zone differs from this machine's, times shift by the difference (D6). Decide whether a zone picker is needed later.
5. **Backup on the real app:**
   - the GTK save dialog offers `tallyhour-backup-<today>.json`;
   - saving over an existing file asks the dialog's own confirm;
   - the file opens as readable JSON.
6. **Restore on the real app, on a scratch data dir first:**
   1. With `TALLYHOUR_DATA_DIR`, make a backup, then add a test entry and a project.
   2. Restore the backup. The test entry and project are gone, and `tallyhour-before-restore-…db` sits in the data dir.
   3. With a timer running in the backup, the tray shows it within a second (plan 7).
   4. Reports, Calendar, Settings and the theme show the restored data without a restart.
   - Only then try it on the real `~/.local/share/tallyhour/`, after copying that folder somewhere safe by hand.
7. **Cancel every dialog** (open file, save file, the import preview and the restore confirm). Nothing changes and no toast appears.
8. **macOS 13+:**
   - the open and save panels filter `.csv` and `.json`;
   - restore writes its safety copy in `~/Library/Application Support/tallyhour/`;
   - `cargo clippy -p tallyhour -- -D warnings` is clean there.

## Self-review

1. **Spec coverage:**
   - §10 Clockify import:
     - the used columns and the ignored Client column: Task 1;
     - format detection, and asking only when ambiguous: Tasks 2, 8 and 11 (D7);
     - the preview with format, row count, new projects and tags, and skipped rows: Tasks 8 and 11;
     - creating missing projects and tags: Tasks 3 and 4;
     - skipping exact duplicates: Tasks 3, 4 and 8;
     - the summary toast: Tasks 8 and 10.
   - §10 backup as versioned JSON through the save dialog: Tasks 5, 7 and 9.
   - §10 and §17 restore (pick, summary, confirm, replace everything, safety copy first): Tasks 6, 9, 10 and 11.
   - §10 no demo data, so no Reset button: Task 13.
   - §6.1 `clockify` in core: Tasks 1–3 (D1). §6.2 transactional writes: Tasks 4 and 6.
   - §7.1 UTC storage and local days: Task 3 (D6). §7.5 the Data settings: Task 11.
   - §11 the parser is unit-tested, and tests run one file at a time: Tasks 1–3 and every run step. §3 offline: Task 13 network check.
   - No schedule or retention (D2): the spec names none.
2. **Step scan:**
   - Every code step names its files and signatures.
   - The rules with choices are fixed in the Interfaces blocks and the Decisions: header matching, evidence, skip order, duplicate key, name matching, colors, version checks, restore order, the safety copy before the transaction, and lock order.
   - Test values are worked out:
     - `11/13` → month first;
     - `11:45 PM` to `12:15 AM` next day → 23:45 to 00:15 (+1 day);
     - `09:30` at UTC+3:30 → 06:00 UTC;
     - 25 bad rows → 20 shown and 5 more;
     - 0 existing projects → palette[0] `#4C8DFF`;
     - `10:15:00` → `_101500`.
3. **Type consistency:**
   - `DateOrder` (Task 2) is the TS type in Tasks 8 and 10–12.
   - `ImportPlan`, `CatalogRef` and `EntryKey` (Task 3) are used by Tasks 4 and 8.
   - `ImportCounts` (Task 4) goes to `ImportMapper::done` (Task 8).
   - `BackupDocument` (Task 5) is used by Tasks 6 and 9.
   - `PickedFile`, `Staging`, `PendingFiles`, `SaveTarget`, `OpenPicker` and `FileFilter` (Task 7) are used by Tasks 8 and 9.
   - `FigureRow` (Task 8) is reused by `RestorePreview` (Task 9) and `FigureList` (Task 11).
   - The `ImportStore` and `BackupStore` methods (Task 10) are what Task 11 calls. `DataSync` takes the existing `Loadable`.
4. **Review Focus:**
   - item 1 → Tasks 2, 8 and 11;
   - item 2 → Tasks 3, 8 and 12 (the mock mirrors it);
   - item 3 → Tasks 6 and 9;
   - item 4 → Tasks 1–3;
   - item 5 → Tasks 10 and 11.
5. **Proportion:** the code blocks are test assertions and type declarations. Bodies are left to the implementer, except for the rule lists (evidence, skip order, restore order) that the tests alone do not pin.
