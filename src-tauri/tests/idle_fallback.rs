use tallyhour_lib::services::IdleFallback;
use tallyhour_lib::types::IdleReading;

#[test]
fn a_failed_read_reuses_the_last_reading_for_five_ticks() {
    let mut fallback = IdleFallback::default();
    assert_eq!(fallback.idle_ms(IdleReading::Ms(600_000)), Some(600_000));
    for _ in 0..5 {
        assert_eq!(fallback.idle_ms(IdleReading::Failed), Some(600_000));
    }
    assert_eq!(fallback.idle_ms(IdleReading::Failed), None);
}

#[test]
fn no_source_forgets_the_last_reading() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(600_000));
    assert_eq!(fallback.idle_ms(IdleReading::NoSource), None);
    assert_eq!(fallback.idle_ms(IdleReading::Failed), None);
}

#[test]
fn no_source_clears_the_failure_count() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(1_000));
    for _ in 0..4 {
        fallback.idle_ms(IdleReading::Failed);
    }
    fallback.idle_ms(IdleReading::NoSource);
    fallback.idle_ms(IdleReading::Ms(2_000));
    for _ in 0..5 {
        assert_eq!(fallback.idle_ms(IdleReading::Failed), Some(2_000));
    }
}
