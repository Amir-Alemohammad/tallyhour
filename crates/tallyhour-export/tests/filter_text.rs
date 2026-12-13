use tallyhour_core::types::report::BillableFilter;
use tallyhour_export::filter_text::FilterText;
use tallyhour_export::types::AppliedFilters;

#[test]
fn filter_text_names_each_active_filter() {
    assert_eq!(
        FilterText::describe(&AppliedFilters {
            project: None,
            tag: None,
            billable: BillableFilter::Any
        }),
        None
    );
    let all = AppliedFilters {
        project: Some("Platform API".into()),
        tag: Some("backend".into()),
        billable: BillableFilter::No,
    };
    assert_eq!(
        FilterText::describe(&all).unwrap(),
        "Project: Platform API · Tag: backend · Non-billable only"
    );
}
