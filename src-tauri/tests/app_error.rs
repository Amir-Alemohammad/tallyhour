use tallyhour_core::types::clockify_error::ClockifyError;
use tallyhour_core::types::error::CoreError;
use tallyhour_core::types::{SettingsField, SettingsIssue};
use tallyhour_lib::errors::AppError;
use tallyhour_store::error::StoreError;

#[test]
fn store_errors_map_to_codes() {
    assert_eq!(
        AppError::from(StoreError::DuplicateName("Research".into())).code(),
        "duplicate_name"
    );
    assert_eq!(AppError::from(StoreError::NotFound).code(), "not_found");
    assert!(matches!(
        AppError::from(StoreError::InvalidBackup("This file is not a Tallyhour backup".into())),
        AppError::InvalidInput(m) if m == "This file is not a Tallyhour backup"
    ));
    assert_eq!(
        AppError::from(StoreError::Core(CoreError::InvalidSpan("x".into()))).code(),
        "invalid_input"
    );
}

#[test]
fn serializes_as_code_and_message() {
    let json =
        serde_json::to_value(AppError::InvalidInput("Give the project a name".into())).unwrap();
    assert_eq!(json["code"], "invalid_input");
    assert!(json["message"]
        .as_str()
        .unwrap()
        .contains("Give the project a name"));
}

#[test]
fn messages_shown_to_the_user() {
    assert_eq!(
        AppError::ProjectHasEntries.to_string(),
        "It has time entries. Archive it instead."
    );
    assert_eq!(
        AppError::DuplicateName("Ops".into()).to_string(),
        "The name “Ops” is already taken"
    );
    let issue = SettingsIssue {
        field: SettingsField::Amount,
        message: "Use at most 4 decimal places".into(),
    };
    assert_eq!(
        AppError::from(CoreError::InvalidSettings(issue)),
        AppError::InvalidInput("Use at most 4 decimal places".into())
    );
    assert_eq!(
        AppError::from(StoreError::ProjectHasEntries(3)).code(),
        "project_has_entries"
    );
    assert_eq!(
        AppError::from(StoreError::DuplicateName("a".into())).code(),
        "duplicate_name"
    );
}

#[test]
fn clockify_refusals_are_shown_as_is() {
    assert_eq!(
        AppError::from(ClockifyError::MissingColumn("End Time")),
        AppError::InvalidInput(
            "Not a Clockify Detailed report CSV (missing column End Time)".into()
        )
    );
    assert_eq!(
        AppError::from(ClockifyError::NotUtf8).code(),
        "invalid_input"
    );
}
