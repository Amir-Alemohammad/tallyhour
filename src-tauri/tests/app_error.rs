use tallyhour_core::types::error::CoreError;
use tallyhour_lib::errors::AppError;
use tallyhour_store::error::StoreError;

#[test]
fn store_errors_map_to_codes() {
    assert_eq!(
        AppError::from(StoreError::DuplicateName("Research".into())).code(),
        "duplicate_name"
    );
    assert_eq!(AppError::from(StoreError::NotFound).code(), "not_found");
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
