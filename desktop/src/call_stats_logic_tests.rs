// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Per-second call stats, speaking-while-muted, Echo Bot and network-strength
//! decisions (`call_stats_logic.rs`, TASK-0943.09).

use teams_cli::calling::network_quality::{REPORT_INTERVAL_MS, Strength};
use teams_cli::calling::{device_health, echo_report};

use super::*;

fn outgoing(muted: bool, server_muted: bool, strength: Strength, people: usize) -> CallSnapshot {
    CallSnapshot {
        active: None,
        outgoing: Some((muted, server_muted, strength, people)),
    }
}

fn active(muted: bool, strength: Strength) -> CallSnapshot {
    CallSnapshot {
        active: Some((muted, strength)),
        outgoing: None,
    }
}

#[test]
fn effective_muted_uses_active_local_mute_and_outgoing_local_or_server_mute() {
    assert_eq!(effective_muted(&CallSnapshot::default()), None);
    assert_eq!(effective_muted(&active(false, Strength::Good)), Some(false));
    assert_eq!(effective_muted(&active(true, Strength::Good)), Some(true));

    // A meeting (outgoing) counts either local mute or server mute as muted.
    assert_eq!(
        effective_muted(&outgoing(false, false, Strength::Good, 5)),
        Some(false)
    );
    assert_eq!(
        effective_muted(&outgoing(true, false, Strength::Good, 5)),
        Some(true)
    );
    assert_eq!(
        effective_muted(&outgoing(false, true, Strength::Good, 5)),
        Some(true),
        "a server-muted attendee is treated as muted for speaking-while-muted"
    );

    // If both slots are populated, the answered call's local mute wins.
    let both = CallSnapshot {
        active: Some((false, Strength::Poor)),
        outgoing: Some((true, true, Strength::Bad, 3)),
    };
    assert_eq!(effective_muted(&both), Some(false));
}

#[test]
fn speaking_while_muted_notifies_only_on_changes_and_clears_when_call_ends() {
    let mut state = CallStatsState::new();
    let muted_meeting = outgoing(false, true, Strength::Good, 4);

    // Teams raises speaking-while-muted once >1 of the last 3 muted seconds
    // exceeded SPEAKING_LEVEL (0.1).
    let a1 = state.step(&muted_meeting, 1_000, || true, || 0.5, |_, _, _| {});
    assert_eq!(a1.speaking_muted, None, "window not full after 1s");
    assert!(a1.keep_running);

    let a2 = state.step(&muted_meeting, 2_000, || true, || 0.5, |_, _, _| {});
    assert_eq!(a2.speaking_muted, None, "window not full after 2s");

    let a3 = state.step(&muted_meeting, 3_000, || false, || 0.02, |_, _, _| {});
    assert_eq!(
        a3.speaking_muted,
        Some(true),
        "2 of 3 loud muted seconds raises the banner"
    );

    // Staying loud while muted does not emit redundant UI updates.
    let a4 = state.step(&muted_meeting, 4_000, || true, || 0.5, |_, _, _| {});
    assert_eq!(a4.speaking_muted, None, "unchanged true emits nothing");

    // If the call ends while speaking_muted is raised, the banner is cleared
    // before the loop exits and no mic/echo hooks are invoked.
    let ended = state.step(
        &CallSnapshot::default(),
        5_000,
        || panic!("take_mic_signal must not run once the call is gone"),
        || panic!("mic_recent_level must not run once the call is gone"),
        |_, _, _| panic!("echo watch must not run once the call is gone"),
    );
    assert!(!ended.keep_running);
    assert_eq!(
        ended.speaking_muted,
        Some(false),
        "ending while raised clears speaking_muted so the banner does not stick"
    );
    assert_eq!(ended.strength_name, None);
    assert_eq!(ended.report_level, None);
    assert!(!ended.log_audio);

    // Ending when speaking_muted is already false emits no clear.
    let ended_quiet = state.step(
        &CallSnapshot::default(),
        6_000,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert!(!ended_quiet.keep_running);
    assert_eq!(ended_quiet.speaking_muted, None);

    // Unmuting lowers the banner on the transition, not again on subsequent quiet ticks.
    let mut state = CallStatsState::new();
    for t in 1..=3 {
        let _ = state.step(&muted_meeting, t * 1_000, || true, || 0.5, |_, _, _| {});
    }
    let unmuted = outgoing(false, false, Strength::Good, 4);
    let lowered = state.step(&unmuted, 4_000, || true, || 0.9, |_, _, _| {});
    assert_eq!(lowered.speaking_muted, Some(false));
    let still_off = state.step(&unmuted, 5_000, || true, || 0.9, |_, _, _| {});
    assert_eq!(still_off.speaking_muted, None);
}

#[test]
fn echo_watch_runs_only_for_outgoing_calls_and_records_mic_and_device_health() {
    let mut state = CallStatsState::new();
    let mut signal_reads = 0;
    let mut echo_calls = Vec::new();

    // Answered (1:1 incoming) call still consumes take_mic_signal each second
    // so the flag doesn't go stale, but never feeds Echo Bot's watch.
    let _ = state.step(
        &active(false, Strength::Good),
        1_000,
        || {
            signal_reads += 1;
            true
        },
        || 0.0,
        |m, s, str_| echo_calls.push((m, s, str_)),
    );
    assert_eq!(signal_reads, 1);
    assert!(
        echo_calls.is_empty(),
        "echo watch only tracks outgoing test calls"
    );

    // Outgoing call passes (effective_muted, mic_signal, outgoing_strength).
    let _ = state.step(
        &outgoing(false, true, Strength::Poor, 2),
        2_000,
        || {
            signal_reads += 1;
            true
        },
        || 0.0,
        |m, s, str_| echo_calls.push((m, s, str_)),
    );
    assert_eq!(signal_reads, 2);
    assert_eq!(echo_calls, vec![(true, true, Strength::Poor)]);

    // record_echo_tick forwards both per-second audio/network state and device
    // health to echo_report::Watch.
    let mut watch = echo_report::Watch::default();
    let unhealthy = device_health::Devices {
        mic: device_health::Open::Permission,
        speaker: device_health::Open::Ok,
        camera: device_health::Open::Ok,
        camera_silent_ms: None,
        online: false,
    };
    record_echo_tick(&mut watch, false, false, Strength::Bad, &unhealthy);
    assert!(
        watch
            .report
            .microphone
            .iter()
            .any(|l| l == echo_report::NEED_PERMISSION),
        "{:?}",
        watch.report
    );
    assert!(
        watch
            .report
            .network
            .iter()
            .any(|l| l == echo_report::CALL_DROP),
        "{:?}",
        watch.report
    );
}

#[test]
fn the_answered_calls_strength_is_shown_and_told() {
    assert_eq!(displayed_strength(&CallSnapshot::default()), None);
    assert_eq!(
        displayed_strength(&outgoing(false, false, Strength::Bad, 3)),
        Some(Strength::Bad)
    );
    assert_eq!(
        displayed_strength(&CallSnapshot {
            active: Some((false, Strength::Poor)),
            outgoing: Some((false, false, Strength::Bad, 3)),
        }),
        Some(Strength::Poor),
        "answered call strength takes precedence over outgoing"
    );

    // What the others are told is what your own bars show.
    let both = CallSnapshot {
        active: Some((false, Strength::Poor)),
        outgoing: Some((false, false, Strength::Bad, 3)),
    };
    let told = CallStatsState::new().step(&both, 1_000, || false, || 0.0, |_, _, _| {});
    assert_eq!(told.strength_name, Some("Poor"));
    assert_eq!(told.report_level, Some(2));
}

#[test]
fn meeting_network_strength_reporting_follows_teams_debounce_and_resets_without_outgoing() {
    let mut state = CallStatsState::new();

    // Initial Good is never published to the meeting.
    let a = state.step(
        &outgoing(false, false, Strength::Good, 10),
        1_000,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.strength_name, Some("Good"));
    assert_eq!(a.report_level, None);

    // Dropping to Poor publishes level 2.
    let a = state.step(
        &outgoing(false, false, Strength::Poor, 10),
        2_000,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.strength_name, Some("Poor"));
    assert_eq!(a.report_level, Some(2));

    // A further change before 10 s (REPORT_INTERVAL_MS) is debounced.
    let a = state.step(
        &outgoing(false, false, Strength::Bad, 10),
        2_000 + REPORT_INTERVAL_MS - 1,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.strength_name, Some("Bad"));
    assert_eq!(a.report_level, None);

    // At 10 s, Bad publishes level 3.
    let a = state.step(
        &outgoing(false, false, Strength::Bad, 10),
        2_000 + REPORT_INTERVAL_MS,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.report_level, Some(3));

    // Switching to an answered-only call (no outgoing meeting) resets the
    // reporter so a later outgoing meeting starting Good does not report a
    // stale recovery from the earlier meeting.
    let a = state.step(
        &active(false, Strength::Good),
        2_000 + 2 * REPORT_INTERVAL_MS,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.strength_name, Some("Good"));
    assert_eq!(a.report_level, None);

    let a = state.step(
        &outgoing(false, false, Strength::Good, 10),
        2_000 + 3 * REPORT_INTERVAL_MS,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(
        a.report_level, None,
        "reset reporter treats a new outgoing meeting's Good as initial, not recovery"
    );

    // In a large meeting (>=100 people), a first poor report is suppressed.
    let a = state.step(
        &outgoing(false, false, Strength::Poor, 100),
        2_000 + 4 * REPORT_INTERVAL_MS,
        || false,
        || 0.0,
        |_, _, _| {},
    );
    assert_eq!(a.report_level, None);
}

#[test]
fn audio_stats_are_logged_only_on_every_fifth_tick() {
    let mut state = CallStatsState::new();
    let call = active(false, Strength::Good);
    let logged: Vec<u64> = (1..=10)
        .filter(|&i| {
            state
                .step(&call, (i as i64) * 1_000, || false, || 0.0, |_, _, _| {})
                .log_audio
        })
        .collect();
    assert_eq!(logged, vec![5, 10]);
}
