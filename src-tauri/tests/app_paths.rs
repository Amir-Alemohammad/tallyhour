mod support;

use std::path::{Path, PathBuf};

use support::tempdir;
use tallyhour_lib::app::AppState;
use tallyhour_lib::paths::AppPaths;

#[test]
fn default_data_folder_is_tallyhour_under_system_data_dir() {
    let paths = AppPaths::resolve(Path::new("/home/u/.local/share"), None);
    assert_eq!(
        paths.db_path(),
        PathBuf::from("/home/u/.local/share/tallyhour/tallyhour.db")
    );
}

#[test]
fn absolute_override_wins_and_relative_is_ignored() {
    assert_eq!(
        AppPaths::resolve(Path::new("/base"), Some("/tmp/th".into())).data_dir(),
        Path::new("/tmp/th")
    );
    assert_eq!(
        AppPaths::resolve(Path::new("/base"), Some("rel".into())).data_dir(),
        Path::new("/base/tallyhour")
    );
}

#[test]
fn opening_state_creates_and_migrates_the_file() {
    let dir = tempdir();
    let paths = AppPaths::resolve(dir.path(), None);
    AppState::open(&paths).unwrap();
    assert!(paths.db_path().exists());
    AppState::open(&paths).unwrap(); // second start-up: migrate is a no-op
}
