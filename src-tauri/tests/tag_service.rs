mod support;

use support::{migrated, utc};
use tallyhour_core::types::entry::EntryDraft;
use tallyhour_core::types::ids::{EntryId, TagId};
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{CatalogService, TagService};
use tallyhour_store::database::Database;
use tallyhour_store::repos::entries::EntryRepo;

fn add_tagged_entry(db: &Database, tag_ids: Vec<TagId>, hour: u32) -> EntryId {
    let start = utc(2026, 11, 2, hour, 0);
    EntryRepo::new(db)
        .create(&EntryDraft {
            description: "work".to_string(),
            project_id: None,
            billable: true,
            tag_ids,
            start_utc_ms: start,
            end_utc_ms: Some(start + 3_600_000),
        })
        .unwrap()
        .id
}

#[test]
fn rows_carry_entry_counts_and_delete_keeps_entries() {
    let db = migrated();
    let catalog = CatalogService::new(&db);
    let backend = catalog.create_tag("backend").unwrap().id;
    catalog.create_tag("team").unwrap();
    let first_entry = add_tagged_entry(&db, vec![TagId(backend)], 9);
    add_tagged_entry(&db, vec![TagId(backend)], 11);
    let svc = TagService::new(&db);

    let rows = svc.rows().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| (r.name.as_str(), r.entry_count))
            .collect::<Vec<_>>(),
        [("backend", 2), ("team", 0)]
    );
    svc.delete(backend).unwrap();
    assert!(EntryRepo::new(&db)
        .get(first_entry)
        .unwrap()
        .tag_ids
        .is_empty());
    assert_eq!(svc.delete(backend).unwrap_err(), AppError::NotFound);
}
