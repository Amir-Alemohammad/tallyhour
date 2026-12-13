use tallyhour_core::types::clockify::ClockStyle;
use tallyhour_core::types::import_plan::ImportPlan;
use tallyhour_lib::app::AppState;
use tallyhour_lib::paths::AppPaths;
use tallyhour_lib::services::ImportReader;
use tallyhour_lib::types::{ImportPreview, PickedFile, StagedImport};

use super::{tempdir, TempDir};

/// The checked-in Clockify report files (shared with core's tests) and the import test helpers.
pub struct ImportFixture;

impl ImportFixture {
    pub const US: &'static [u8] =
        include_bytes!("../../../crates/tallyhour-core/tests/fixtures/clockify/us_12h_bom.csv");
    pub const AMBIGUOUS: &'static [u8] =
        include_bytes!("../../../crates/tallyhour-core/tests/fixtures/clockify/ambiguous.csv");
    pub const MIXED: &'static [u8] =
        include_bytes!("../../../crates/tallyhour-core/tests/fixtures/clockify/mixed.csv");
    pub const BAD_TIME_25_ROWS: &'static [u8] = include_bytes!(
        "../../../crates/tallyhour-core/tests/fixtures/clockify/bad_time_25_rows.csv"
    );

    /// `bytes` as a picked `report.csv`.
    pub fn file(bytes: &[u8]) -> PickedFile {
        PickedFile {
            name: "report.csv".into(),
            bytes: bytes.to_vec(),
        }
    }

    /// `bytes` read and staged as the pick command stages them.
    pub fn staged(bytes: &[u8]) -> StagedImport {
        ImportReader::read(Self::file(bytes)).unwrap()
    }

    /// Every figure as `(label, value)`, in order.
    pub fn figures(preview: &ImportPreview) -> Vec<(&str, &str)> {
        preview
            .figures
            .iter()
            .map(|f| (f.label.as_str(), f.value.as_str()))
            .collect()
    }

    /// The value of the figure called `label`.
    pub fn figure<'a>(preview: &'a ImportPreview, label: &str) -> &'a str {
        &preview
            .figures
            .iter()
            .find(|f| f.label == label)
            .unwrap()
            .value
    }

    /// A migrated database in a temp folder, behind the app's lock. Keep the folder alive.
    pub fn state() -> (TempDir, AppState) {
        let dir = tempdir();
        let state = AppState::open(&AppPaths::resolve(dir.path(), None)).unwrap();
        (dir, state)
    }

    /// Renames the entries table away, so the next read of entries fails as a database error.
    pub fn break_entries_table(state: &AppState) {
        state
            .with_db(|db| {
                db.conn()
                    .execute_batch("ALTER TABLE entries RENAME TO entries_gone")
                    .unwrap();
                Ok(())
            })
            .unwrap();
    }

    /// `bytes` written to `report.csv` in `dir`, as the open dialog would pick it.
    pub fn on_disk(dir: &TempDir, bytes: &[u8]) -> std::path::PathBuf {
        let path = dir.path().join("report.csv");
        std::fs::write(&path, bytes).unwrap();
        path
    }

    /// A plan that writes and skips nothing, to fill in with struct update syntax.
    pub fn empty_plan() -> ImportPlan {
        ImportPlan {
            entries: vec![],
            new_projects: vec![],
            new_tags: vec![],
            duplicates: 0,
            skipped: vec![],
            row_count: 0,
            clock: ClockStyle::H24,
            first_date: None,
            last_date: None,
        }
    }
}
