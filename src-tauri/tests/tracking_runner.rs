mod support;

use chrono::NaiveTime;
use support::runner_rig::RunnerRig;
use support::{fields, migrated};
use tallyhour_core::types::Settings;
use tallyhour_core::zone::FixedOffsetZone;
use tallyhour_lib::errors::AppError;
use tallyhour_lib::services::{DataReset, TimerService, TrackingSnapshotService};
use tallyhour_lib::types::{TrayChange, TrayMenu};
use tallyhour_lib::views::NoticeFactory;
use tallyhour_store::repos::settings::SettingsRepo;

#[test]
fn first_step_draws_the_tracking_tray() {
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.runner.step(RunnerRig::mon_0930());
    assert_eq!(
        rig.tray.changes()[1],
        TrayChange::Title(Some("● 1:24:05".into()))
    );
    assert!(matches!(
        rig.tray.changes()[0],
        TrayChange::Menu(TrayMenu::Tracking { .. })
    ));
    rig.runner.step(RunnerRig::mon_0930());
    assert_eq!(rig.tray.changes().len(), 3); // nothing new for an equal model
}

#[test]
fn coming_back_asks_once_and_does_not_stack() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert_eq!(rig.ui.prompts().len(), 1);
    assert_eq!(rig.ui.prompts()[0].away_label, "12 min"); // 718 s, half up
    assert!(rig.inbox.pending().is_some());
    rig.idle.set(Some(900_000));
    rig.runner.step(t + 1_020_000);
    rig.idle.set(Some(1_000));
    rig.runner.step(t + 1_100_000);
    assert_eq!(rig.ui.prompts().len(), 1); // still the first prompt
    assert!(rig.inbox.pending().is_some());
    assert_eq!(rig.ui.timer_changes(), 0);
}

#[test]
fn the_start_reminder_is_sent_once() {
    let mut rig = RunnerRig::new(None);
    rig.runner.step(RunnerRig::mon_0930());
    rig.runner.step(RunnerRig::mon_0930() + 1_000);
    assert_eq!(
        rig.notifier.sent(),
        vec![NoticeFactory::start(
            NaiveTime::from_hms_opt(9, 30, 0).unwrap()
        )]
    );
}

#[test]
fn an_old_running_entry_warns_on_the_first_step() {
    let mut rig = RunnerRig::new(Some(RunnerRig::spec_hours_old(12)));
    rig.runner.step(RunnerRig::mon_0930());
    let sent = rig.notifier.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].title, "Timer still running");
    assert_eq!(
        sent[0].body,
        "The timer on Platform API has run for 12:00. Stop it if you forgot."
    );
    rig.runner.step(RunnerRig::mon_0930() + 1_000);
    assert_eq!(rig.notifier.sent().len(), 1);
}

#[test]
fn a_panicking_tick_is_caught_and_the_next_tick_runs() {
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.snapshots.explode();
    rig.runner.step(RunnerRig::mon_0930()); // must not unwind out of the loop
    assert!(rig.tray.changes().is_empty());
    rig.run(Some(RunnerRig::spec()));
    rig.runner.step(RunnerRig::mon_0930());
    assert_eq!(
        rig.tray.changes()[1],
        TrayChange::Title(Some("● 1:24:05".into()))
    );
}

#[test]
fn a_failed_snapshot_changes_nothing() {
    let mut rig = RunnerRig::new(None);
    rig.snapshots
        .set(Err(AppError::Database("disk I/O error".into())));
    rig.idle.set(Some(600_000));
    rig.runner.step(RunnerRig::mon_0930());
    assert!(rig.tray.changes().is_empty());
    assert!(rig.notifier.sent().is_empty());
    assert!(rig.ui.prompts().is_empty());
    assert!(rig.inbox.pending().is_none());
}

#[test]
fn a_failed_snapshot_leaves_an_open_prompt_pending() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());

    rig.snapshots
        .set(Err(AppError::Database("disk I/O error".into())));
    rig.runner.step(t + 121_000);
    assert!(rig.inbox.pending().is_some());
    assert_eq!(rig.ui.timer_changes(), 0);
}

#[test]
fn the_snapshot_reads_the_running_entry_and_settings() {
    let db = migrated();
    let zone = FixedOffsetZone::new(0);
    let mut settings = Settings::default();
    settings.tracking.show_in_top_bar = false;
    SettingsRepo::new(&db).save(&settings).unwrap();
    TimerService::new(&db, &zone)
        .start(&fields("Spec"), RunnerRig::mon_0930())
        .unwrap();
    let snapshot = TrackingSnapshotService::new(&db, &zone).snapshot().unwrap();
    assert!(snapshot.running.is_some());
    assert!(!snapshot.tracking.show_in_top_bar);
}

#[test]
fn a_stopped_timer_expires_the_open_prompt_and_the_watch_resumes() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());

    rig.run(None); // stopped from the tray while the dialog waits
    rig.runner.step(t + 121_000);
    assert!(rig.inbox.pending().is_none());
    assert_eq!(rig.ui.timer_changes(), 1);

    rig.run(Some(RunnerRig::next_entry(t + 130_000)));
    rig.idle.set(Some(1_000));
    rig.runner.step(t + 131_000);
    rig.idle.set(Some(660_000));
    rig.runner.step(t + 800_000);
    rig.idle.set(Some(1_000));
    rig.runner.step(t + 801_000);
    assert_eq!(rig.ui.prompts().len(), 2); // the watch asks again
    assert_eq!(rig.ui.prompts()[1].entry_id, 9); // about the new entry
    assert_eq!(rig.ui.prompts()[1].entry_start_ms, t + 130_000);
    assert!(rig.ui.prompts()[1].prompt_id > rig.ui.prompts()[0].prompt_id);
    assert_eq!(rig.inbox.pending(), Some(rig.ui.prompts()[1].clone()));
    assert_eq!(rig.ui.prompts()[1].project_name, "Mobile App");
    assert_eq!(rig.ui.timer_changes(), 1);
}

#[test]
fn the_tick_that_expires_a_prompt_also_observes() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());

    // The entry is replaced (same id, an hour earlier start) while the user is already away.
    rig.run(Some(RunnerRig::spec_started(t - 3_600_000)));
    rig.idle.set(Some(660_000));
    rig.runner.step(t + 121_000); // expires the prompt, and the watch sees the away stretch
    assert!(rig.inbox.pending().is_none());
    assert_eq!(rig.ui.timer_changes(), 1);
    rig.idle.set(Some(1_000));
    rig.runner.step(t + 122_000);
    assert_eq!(rig.ui.prompts().len(), 2);
}

#[test]
fn a_reused_entry_id_with_a_new_start_expires_the_prompt() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());

    rig.run(Some(RunnerRig::spec_started(t + 121_000))); // same id 7, new start
    rig.runner.step(t + 122_000);
    assert!(rig.inbox.pending().is_none());
    assert_eq!(rig.ui.timer_changes(), 1);
}

#[test]
fn one_failed_idle_read_does_not_end_the_away_stretch() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.fail();
    rig.runner.step(t + 1_000);
    assert!(rig.ui.prompts().is_empty());
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert_eq!(rig.ui.prompts().len(), 1);
    assert_eq!(rig.ui.prompts()[0].away_label, "12 min"); // 718 s, the whole stretch
}

#[test]
fn six_failed_idle_reads_in_a_row_behave_as_no_source() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.fail();
    for tick in 1..=5 {
        rig.runner.step(t + tick * 1_000);
    }
    assert!(rig.ui.prompts().is_empty()); // five reuse the last reading
    rig.runner.step(t + 6_000);
    assert_eq!(rig.ui.prompts().len(), 1); // no source: the stretch ends now
    assert_eq!(rig.ui.prompts()[0].away_label, "10 min"); // 606 s
}

#[test]
fn a_good_read_resets_the_failure_count() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.fail();
    for tick in 1..=5 {
        rig.runner.step(t + tick * 1_000);
    }
    rig.idle.set(Some(606_000));
    rig.runner.step(t + 6_000);
    rig.idle.fail();
    for tick in 7..=11 {
        rig.runner.step(t + tick * 1_000);
    }
    assert!(rig.ui.prompts().is_empty());
}

#[test]
fn a_restore_forgets_the_long_timer_warning_and_redraws_the_tray() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec_hours_old(12)));
    rig.runner.step(t);
    let drawn = rig.tray.changes().len();
    rig.runner.step(t + 1_000);
    assert_eq!(rig.notifier.sent().len(), 1);
    DataReset::new(&rig.inbox).after_restore(&rig.ui);
    rig.epoch.bump();
    assert_eq!(rig.ui.timer_changes(), 1);
    rig.runner.step(t + 2_000); // sees the restore: forgets, and skips this tick
    assert_eq!(rig.notifier.sent().len(), 1);
    rig.runner.step(t + 3_000);
    assert_eq!(rig.notifier.sent().len(), 2); // the restored entry warns again
    let redrawn = &rig.tray.changes()[rig.tray.changes().len() - drawn..];
    assert!(matches!(
        redrawn[0],
        TrayChange::Menu(TrayMenu::Tracking { .. })
    ));
    rig.runner.step(t + 4_000);
    assert_eq!(rig.notifier.sent().len(), 2); // and only once
}

#[test]
fn a_restore_forgets_the_away_stretch_and_the_waiting_prompt() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());
    DataReset::new(&rig.inbox).after_restore(&rig.ui);
    rig.epoch.bump();
    assert!(rig.inbox.pending().is_none());
    rig.runner.step(t + 700_000); // sees the restore and skips this tick
    rig.idle.set(Some(600_000));
    rig.runner.step(t + 720_000);
    rig.epoch.bump(); // another restore while the user was away
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 840_000); // skipped
    rig.runner.step(t + 841_000);
    assert_eq!(rig.ui.prompts().len(), 1); // nothing asked about the stretch before the restore
    assert!(rig.inbox.pending().is_none());
}

#[test]
fn a_restore_landing_while_the_tick_reads_the_snapshot_warns_once() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec_hours_old(12)));
    rig.snapshots.restore_during_next_read(&rig.epoch);
    rig.runner.step(t);
    rig.runner.step(t + 1_000);
    rig.runner.step(t + 2_000);
    assert_eq!(rig.notifier.sent().len(), 1);
}

#[test]
fn a_restore_landing_while_the_tick_reads_the_snapshot_asks_nothing_stale() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.snapshots.restore_during_next_read(&rig.epoch);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    rig.runner.step(t + 121_000);
    assert!(rig.ui.prompts().is_empty());
    assert!(rig.inbox.pending().is_none());
}

#[test]
fn the_runner_drops_a_waiting_prompt_when_the_data_is_replaced() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec()));
    rig.idle.set(Some(600_000));
    rig.runner.step(t);
    rig.idle.set(Some(2_000));
    rig.runner.step(t + 120_000);
    assert!(rig.inbox.pending().is_some());
    rig.epoch.bump();
    rig.runner.step(t + 121_000);
    assert!(rig.inbox.pending().is_none());
    assert_eq!(rig.ui.timer_changes(), 1);
}

#[test]
fn a_restore_landing_just_after_the_snapshot_read_skips_the_old_snapshot() {
    let t = RunnerRig::mon_0930();
    let mut rig = RunnerRig::new(Some(RunnerRig::spec_hours_old(12)));
    rig.snapshots.restore_during_next_read(&rig.epoch); // serves the entry the restore removed
    rig.runner.step(t);
    assert!(rig.notifier.sent().is_empty());
    assert!(rig.tray.changes().is_empty());
    rig.run(None); // the restored data has no running entry
    rig.runner.step(t + 1_000);
    assert_eq!(
        rig.notifier.sent(),
        vec![NoticeFactory::start(
            NaiveTime::from_hms_opt(9, 30, 0).unwrap()
        )]
    ); // only the start reminder: no warning about the removed entry
    assert_eq!(rig.tray.changes()[0], TrayChange::Menu(TrayMenu::Idle));
}
