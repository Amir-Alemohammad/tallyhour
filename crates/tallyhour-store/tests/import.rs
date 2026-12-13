mod support;

use std::collections::HashSet;

use support::{draft, finished, migrated, seeded, PlanFixture};
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::import_plan::{CatalogRef, ImportKey};
use tallyhour_store::constants::IMPORT_COLOR_MISSING;
use tallyhour_store::error::StoreError;
use tallyhour_store::repos::entries::EntryRepo;
use tallyhour_store::repos::import::ImportRepo;
use tallyhour_store::repos::projects::ProjectRepo;
use tallyhour_store::repos::tags::TagRepo;
use tallyhour_store::types::import_counts::ImportCounts;

#[test]
fn applies_the_plan_creating_projects_tags_and_entries() {
    let db = migrated();
    let (api, backend) = seeded(&db);
    let plan = PlanFixture::plan(
        &["Ops"],
        &["api"],
        vec![
            PlanFixture::planned(
                "Spec",
                Some(CatalogRef::Existing(api)),
                vec![CatalogRef::Existing(backend), CatalogRef::New(0)],
                1_000,
                61_000,
            ),
            PlanFixture::planned("Deploy", Some(CatalogRef::New(0)), vec![], 70_000, 130_000),
        ],
    );
    assert_eq!(
        ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]).unwrap(),
        ImportCounts {
            entries: 2,
            projects: 1,
            tags: 1
        }
    );
    let ops = ProjectRepo::new(&db)
        .list(true)
        .unwrap()
        .into_iter()
        .find(|p| p.name == "Ops")
        .unwrap();
    assert_eq!(
        (
            ops.color.as_str(),
            ops.billable_default,
            ops.estimate_minutes
        ),
        ("#2BB3A3", true, None)
    );
    let entries = EntryRepo::new(&db).list_between(0, 200_000).unwrap();
    let spec = entries.iter().find(|e| e.description == "Spec").unwrap();
    let deploy = entries.iter().find(|e| e.description == "Deploy").unwrap();
    assert_eq!(spec.tag_ids.len(), 2);
    assert_eq!(
        (deploy.project_id, deploy.start_utc_ms, deploy.end_utc_ms),
        (Some(ops.id), 70_000, Some(130_000))
    );
}

#[test]
fn a_failing_row_rolls_the_whole_import_back() {
    let db = migrated();
    seeded(&db);
    let plan = PlanFixture::plan(
        &["Ops"],
        &["api"],
        vec![
            PlanFixture::planned(
                "ok",
                Some(CatalogRef::New(0)),
                vec![CatalogRef::New(0)],
                1_000,
                61_000,
            ),
            PlanFixture::planned(
                "bad",
                Some(CatalogRef::Existing(ProjectId(999))), // the foreign key fails
                vec![],
                70_000,
                130_000,
            ),
        ],
    );
    assert!(ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]).is_err());
    assert_eq!(ProjectRepo::new(&db).list(true).unwrap().len(), 1);
    assert_eq!(TagRepo::new(&db).list().unwrap().len(), 1);
    assert_eq!(EntryRepo::new(&db).count().unwrap(), 0);
}

#[test]
fn fewer_colors_than_new_projects_writes_nothing() {
    let db = migrated();
    let plan = PlanFixture::plan(
        &["Ops", "Docs"],
        &["api"],
        vec![PlanFixture::planned(
            "Deploy",
            Some(CatalogRef::New(1)),
            vec![CatalogRef::New(0)],
            1_000,
            61_000,
        )],
    );
    assert!(matches!(
        ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]),
        Err(StoreError::InvalidEntry(m)) if m == IMPORT_COLOR_MISSING
    ));
    assert_eq!(
        (
            ProjectRepo::new(&db).list(true).unwrap().len(),
            TagRepo::new(&db).list().unwrap().len(),
            EntryRepo::new(&db).count().unwrap()
        ),
        (0, 0, 0)
    );
}

#[test]
fn a_new_project_clashing_in_case_with_a_seeded_one_writes_nothing() {
    let db = migrated();
    seeded(&db);
    let plan = PlanFixture::plan(
        &["platform api"],
        &["api"],
        vec![PlanFixture::planned(
            "Deploy",
            Some(CatalogRef::New(0)),
            vec![CatalogRef::New(0)],
            1_000,
            61_000,
        )],
    );
    assert!(matches!(
        ImportRepo::new(&db).apply(&plan, &["#2BB3A3"]),
        Err(StoreError::DuplicateName(name)) if name == "platform api"
    ));
    assert_eq!(
        (
            ProjectRepo::new(&db).list(true).unwrap().len(),
            TagRepo::new(&db).list().unwrap().len(),
            EntryRepo::new(&db).count().unwrap()
        ),
        (1, 1, 0)
    );
}

#[test]
fn keys_cover_finished_entries_in_range_only() {
    let db = migrated();
    let repo = EntryRepo::new(&db);
    repo.create(&finished("in", 1_000, 2_000)).unwrap();
    repo.create(&finished("out", 9_000, 9_500)).unwrap();
    repo.start_timer(&draft("running"), 1_500).unwrap();
    assert_eq!(
        repo.keys_between(0, 5_000).unwrap(),
        HashSet::from([ImportKey {
            start_utc_ms: 1_000,
            end_utc_ms: 2_000,
            description: "in".into()
        }])
    );
    assert_eq!(repo.count().unwrap(), 3);
}
