mod support;

use support::import_fixture::ImportFixture;
use tallyhour_store::repos::projects::ProjectRepo;

#[test]
fn a_panic_inside_with_db_does_not_lock_the_database_for_good() {
    let (_dir, state) = ImportFixture::state();
    let crashed = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                state.with_db(|db| -> Result<(), _> {
                    let _unfinished = db.conn().unchecked_transaction().unwrap();
                    ProjectRepo::new(db).create("Half done", "#4C8DFF", true, None)?;
                    panic!("a command failed mid-transaction");
                })
            })
            .join()
    });
    assert!(crashed.is_err());
    let names = state.with_db(|db| Ok(ProjectRepo::new(db).list(true)?));
    assert_eq!(names.map(|projects| projects.len()), Ok(0));
}
