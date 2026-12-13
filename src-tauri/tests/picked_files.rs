mod support;

use support::{tempdir, PickedFixture};
use tallyhour_export::types::ExportFormat;
use tallyhour_lib::app::PendingFiles;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{PickedFileReader, SaveTarget, Staging};
use tallyhour_lib::types::{ExportSaved, FileFilter};

#[test]
fn save_target_adds_the_extension_and_never_overwrites_unseen_files() {
    let dir = tempdir();
    assert_eq!(
        SaveTarget::resolve(dir.path().join("mine"), "json").unwrap(),
        dir.path().join("mine.json")
    );
    assert_eq!(
        SaveTarget::resolve(dir.path().join("x.JSON"), "json").unwrap(),
        dir.path().join("x.JSON")
    );
    std::fs::write(dir.path().join("taken.json"), "{}").unwrap();
    assert_eq!(
        SaveTarget::resolve(dir.path().join("taken"), "json"),
        Err(AppError::InvalidInput("taken.json already exists".into()))
    );
}

#[test]
fn save_target_writes_over_an_older_file_and_leaves_no_temp_file() {
    let dir = tempdir();
    let target = dir.path().join("backup.json");
    std::fs::write(&target, "old").unwrap();
    let saved = SaveTarget::write(&target, b"new").unwrap();
    assert_eq!(
        saved,
        ExportSaved {
            file_name: "backup.json".into(),
            path: target.to_string_lossy().into_owned(),
        }
    );
    assert_eq!(std::fs::read(&target).unwrap(), b"new");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn a_failed_save_destroys_nothing_and_leaves_no_temp_file() {
    let dir = tempdir();
    let target = dir.path().join("occupied");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("inside"), "kept").unwrap();
    assert!(matches!(
        SaveTarget::write(&target, b"new"),
        Err(AppError::Io(_))
    ));
    assert_eq!(std::fs::read(target.join("inside")).unwrap(), b"kept");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    let missing = dir.path().join("no-such-folder").join("x.json");
    assert!(matches!(
        SaveTarget::write(&missing, b"x"),
        Err(AppError::Io(_))
    ));
}

#[test]
fn a_leftover_temp_file_neither_blocks_nor_is_deleted_by_a_save() {
    let dir = tempdir();
    let target = dir.path().join("backup.json");
    let leftover = dir
        .path()
        .join(format!("backup.json.{}.0.tmp", std::process::id()));
    std::fs::write(&leftover, "not mine").unwrap();
    SaveTarget::write(&target, b"new").unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), b"new");
    assert_eq!(std::fs::read(&leftover).unwrap(), b"not mine");
}

#[test]
fn a_filter_is_made_from_an_export_format() {
    let filter = FileFilter::from(ExportFormat::Json);
    assert_eq!(
        (filter.label, filter.extension),
        (ExportFormat::Json.label(), "json")
    );
}

#[test]
fn reads_a_picked_file_under_the_cap() {
    let dir = tempdir();
    let path = dir.path().join("report.csv");
    std::fs::write(&path, vec![b'a'; 1_048_577]).unwrap();
    assert_eq!(
        PickedFileReader::read(&path, 1_048_576),
        Err(AppError::InvalidInput(
            "That file is too large (over 1 MB)".into()
        ))
    );
    let file = PickedFileReader::read(&path, 2 * 1_048_576).unwrap();
    assert_eq!(
        (file.name.as_str(), file.bytes.len()),
        ("report.csv", 1_048_577)
    );
}

#[test]
fn a_file_exactly_at_the_cap_is_read() {
    let dir = tempdir();
    let path = dir.path().join("edge.csv");
    std::fs::write(&path, vec![b'a'; 1_048_576]).unwrap();
    assert_eq!(
        PickedFileReader::read(&path, 1_048_576)
            .unwrap()
            .bytes
            .len(),
        1_048_576
    );
}

#[test]
fn only_regular_files_are_read() {
    let dir = tempdir();
    assert_eq!(
        PickedFileReader::read(dir.path(), 1_048_576),
        Err(AppError::InvalidInput("Pick a file, not a folder".into()))
    );
    assert!(PickedFileReader::read(&dir.path().join("missing.csv"), 1_048_576).is_err());
}

#[test]
fn staging_holds_one_value_until_cleared() {
    let staging = Staging::<u32>::default();
    let again = Err(AppError::InvalidInput("Pick the file again".into()));
    assert_eq!(staging.with(|v| Ok(*v)), again);
    staging.put(7);
    assert_eq!(staging.with(|v| Ok(*v + 1)), Ok(8));
    assert_eq!(staging.with(|v| Ok(*v + 1)), Ok(8));
    staging.clear();
    assert!(staging.with(|v| Ok(*v)).is_err());
}

#[test]
fn take_removes_the_value_so_a_second_take_finds_nothing() {
    let staging = Staging::<u32>::default();
    staging.put(3);
    assert_eq!(staging.take().map(|taken| taken.value), Ok(3));
    assert_eq!(
        staging.take().map(|taken| taken.value),
        Err(AppError::InvalidInput("Pick the file again".into()))
    );
}

#[test]
fn put_back_restages_a_value_when_nothing_changed_since_take() {
    let staging = Staging::<u32>::default();
    staging.put(3);
    let taken = staging.take().unwrap();
    staging.put_back(taken);
    assert_eq!(staging.with(|v| Ok(*v)), Ok(3));
}

#[test]
fn a_cancel_after_take_wins_over_put_back() {
    let staging = Staging::<u32>::default();
    staging.put(3);
    let taken = staging.take().unwrap();
    staging.clear();
    staging.put_back(taken);
    assert!(staging.with(|v| Ok(*v)).is_err());
}

#[test]
fn a_newer_pick_taken_meanwhile_is_never_replaced_by_an_older_put_back() {
    let staging = Staging::<u32>::default();
    staging.put(1);
    let older = staging.take().unwrap();
    staging.put(2);
    let newer = staging.take().unwrap();
    staging.put_back(older);
    assert!(staging.with(|v| Ok(*v)).is_err());
    staging.put_back(newer);
    assert_eq!(staging.with(|v| Ok(*v)), Ok(2));
}

#[test]
fn a_new_pick_replaces_the_staged_value() {
    let pending = PendingFiles::default();
    pending.import.put(PickedFixture::staged("a.csv"));
    pending.import.put(PickedFixture::staged("b.csv"));
    assert_eq!(pending.import.take().unwrap().value.file_name, "b.csv");
}

#[test]
fn the_webview_has_no_file_permissions() {
    let caps: serde_json::Value =
        serde_json::from_str(include_str!("../capabilities/default.json")).unwrap();
    assert_eq!(caps["permissions"], serde_json::json!(["core:default"]));
}

#[cfg(unix)]
#[test]
fn a_fifo_is_refused_without_waiting_for_a_writer() {
    let dir = tempdir();
    let fifo = dir.path().join("pipe.csv");
    assert!(std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success());
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(PickedFileReader::read(&fifo, 1_048_576));
    });
    let read = receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("reading a FIFO blocked instead of being refused");
    assert_eq!(
        read,
        Err(AppError::InvalidInput("Pick a file, not a folder".into()))
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_file_that_reports_no_size_is_still_capped_while_reading() {
    let status = std::path::Path::new("/proc/self/status");
    assert_eq!(
        PickedFileReader::read(status, 16),
        Err(AppError::InvalidInput(
            "That file is too large (over 0 MB)".into()
        ))
    );
}
