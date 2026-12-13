mod support;

use support::migrated;
use tallyhour_core::types::ids::ProjectId;
use tallyhour_core::types::ThemeChoice;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{CatalogService, ProjectPalette, ThemeService};
use tallyhour_store::repos::projects::ProjectRepo;

#[test]
fn quick_create_trims_and_cycles_palette() {
    let db = migrated();
    let svc = CatalogService::new(&db);
    assert_eq!(
        svc.create_project("  Research ").unwrap().name.as_str(),
        "Research"
    );
    assert_eq!(svc.projects(true).unwrap()[0].color, "#4C8DFF");
    assert_eq!(svc.create_project("Ops").unwrap().color, "#F28C38");
    assert!(svc.create_project("Ops2").unwrap().billable_default);
}

#[test]
fn colors_for_several_new_projects_continue_the_palette_and_wrap() {
    let db = migrated();
    let svc = CatalogService::new(&db);
    for name in ["A", "B", "C", "D", "E", "F", "G"] {
        svc.create_project(name).unwrap();
    }
    assert_eq!(
        ProjectPalette::next_n(&db, 3).unwrap(),
        vec!["#8A949B", "#4C8DFF", "#F28C38"]
    );
    assert_eq!(ProjectPalette::next(&db).unwrap(), "#8A949B");
    assert!(ProjectPalette::next_n(&db, 0).unwrap().is_empty());
}

#[test]
fn empty_and_duplicate_project_names_are_refused() {
    let db = migrated();
    let svc = CatalogService::new(&db);
    assert!(
        matches!(svc.create_project("   "), Err(AppError::InvalidInput(m)) if m == "Give the project a name")
    );
    svc.create_project("Research").unwrap();
    assert!(matches!(
        svc.create_project("research"),
        Err(AppError::DuplicateName(_))
    ));
    svc.create_project("Ärger").unwrap();
    assert!(matches!(
        svc.create_project("ärger"),
        Err(AppError::DuplicateName(_))
    ));
}

#[test]
fn create_tag_returns_existing_case_insensitively() {
    let db = migrated();
    let svc = CatalogService::new(&db);
    let a = svc.create_tag("backend").unwrap();
    assert_eq!(svc.create_tag(" Backend ").unwrap().id, a.id);
    assert_eq!(svc.tags().unwrap().len(), 1);
    assert!(
        matches!(svc.create_tag("  "), Err(AppError::InvalidInput(m)) if m == "Give the tag a name")
    );
}

#[test]
fn theme_defaults_to_system_and_persists() {
    let db = migrated();
    let svc = ThemeService::new(&db);
    assert_eq!(svc.theme().unwrap(), ThemeChoice::System);
    assert_eq!(
        svc.set_theme(ThemeChoice::Light).unwrap(),
        ThemeChoice::Light
    );
    assert_eq!(ThemeService::new(&db).theme().unwrap(), ThemeChoice::Light);
}

#[test]
fn palette_counts_archived_projects_and_wraps() {
    let db = migrated();
    let svc = CatalogService::new(&db);
    let ids: Vec<i64> = (1..=8)
        .map(|n| svc.create_project(&format!("P{n}")).unwrap().id)
        .collect();
    ProjectRepo::new(&db)
        .set_archived(ProjectId(ids[2]), true)
        .unwrap();
    let ninth = svc.create_project("Ninth").unwrap();
    assert_eq!(ninth.color, "#4C8DFF");
    assert_eq!(svc.create_project("Tenth").unwrap().color, "#F28C38");
}
