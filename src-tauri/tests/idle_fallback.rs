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
fn one_no_source_during_an_away_stretch_keeps_it() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(600_000));
    assert_eq!(fallback.idle_ms(IdleReading::NoSource), Some(600_000));
}

#[test]
fn six_no_sources_in_a_row_clear_the_reading() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(600_000));
    for _ in 0..5 {
        assert_eq!(fallback.idle_ms(IdleReading::NoSource), Some(600_000));
    }
    assert_eq!(fallback.idle_ms(IdleReading::NoSource), None);
    assert_eq!(fallback.idle_ms(IdleReading::Failed), None);
}

#[test]
fn no_source_and_failed_count_together() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(600_000));
    for reading in [
        IdleReading::NoSource,
        IdleReading::Failed,
        IdleReading::NoSource,
        IdleReading::Failed,
        IdleReading::NoSource,
    ] {
        assert_eq!(fallback.idle_ms(reading), Some(600_000));
    }
    assert_eq!(fallback.idle_ms(IdleReading::Failed), None);
}

#[test]
fn no_source_without_a_reading_stays_no_source() {
    let mut fallback = IdleFallback::default();
    assert_eq!(fallback.idle_ms(IdleReading::NoSource), None);
    assert_eq!(fallback.idle_ms(IdleReading::Failed), None);
}

#[test]
fn a_good_read_clears_the_count_of_no_sources() {
    let mut fallback = IdleFallback::default();
    fallback.idle_ms(IdleReading::Ms(1_000));
    for _ in 0..4 {
        fallback.idle_ms(IdleReading::NoSource);
    }
    fallback.idle_ms(IdleReading::Ms(2_000));
    for _ in 0..5 {
        assert_eq!(fallback.idle_ms(IdleReading::NoSource), Some(2_000));
    }
}
