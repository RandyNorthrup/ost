// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Per-second call stats, speaking-while-muted, Echo Bot health and remote
//! network-strength reporting decisions, moved out of `spawn_call_stats_logger`
//! so they are measured and unit-tested apart from the live call slot and
//! Qt-thread glue (TASK-0943.09).

use teams_cli::calling::{device_health, echo_report, muted_speech, network_quality};

/// Snapshot of what the call slot knows for one 1-second stats tick:
/// - `active`: an answered call's `(is_muted, network_strength)`;
/// - `outgoing`: a placed or joined call's `(is_muted, is_server_muted, network_strength, roster_people)`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct CallSnapshot {
    pub active: Option<(bool, network_quality::Strength)>,
    pub outgoing: Option<(bool, bool, network_quality::Strength, usize)>,
}

/// What `spawn_call_stats_logger` applies after one 1-second tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct TickAction {
    /// New `callSpeakingWhileMuted` value when it changed, or `Some(false)` to
    /// clear the banner if the call ended while it was raised.
    pub speaking_muted: Option<bool>,
    /// False once neither an active nor an outgoing call remains: the loop exits.
    pub keep_running: bool,
    /// Teams' network strength label (`"Good"`, `"Poor"`, `"Bad"`) for the
    /// name tag's bars while a call runs.
    pub strength_name: Option<&'static str>,
    /// Quality level (`1`, `2`, `3`) to publish to the meeting (`network_state_op`),
    /// when Teams' `reportToRemote` rules say one is due.
    pub report_level: Option<u8>,
    /// True on every 5th tick while a call runs: log the call's audio counters.
    pub log_audio: bool,
}

/// Effective mic mute state for speaking-while-muted and Echo Bot checks:
/// an answered call takes precedence and checks local mute only; a placed or
/// joined call counts either local mute or server mute as muted.
pub(super) fn effective_muted(snap: &CallSnapshot) -> Option<bool> {
    match (snap.active, snap.outgoing) {
        (Some((muted, _)), _) => Some(muted),
        (None, Some((muted, server_muted, _, _))) => Some(muted || server_muted),
        (None, None) => None,
    }
}

/// The call's network strength for your name tag's bars: answered call first,
/// else placed or joined call.
pub(super) fn displayed_strength(snap: &CallSnapshot) -> Option<network_quality::Strength> {
    snap.active
        .map(|(_, s)| s)
        .or_else(|| snap.outgoing.map(|(_, _, s, _)| s))
}

/// Advance the Echo Bot test call watch by one second with mic signal, network
/// strength and current device health.
pub(super) fn record_echo_tick(
    watch: &mut echo_report::Watch,
    muted: bool,
    signal: bool,
    strength: network_quality::Strength,
    devices: &device_health::Devices,
) {
    watch.second(muted, signal, strength);
    watch.devices(devices);
}

/// State carried across `spawn_call_stats_logger`'s 1-second ticks.
#[derive(Debug, Default)]
pub(super) struct CallStatsState {
    tick: u64,
    muted_speech: muted_speech::Detector,
    speaking_muted: bool,
    nsi_report: network_quality::Reporter,
}

impl CallStatsState {
    pub(super) fn new() -> Self {
        Self {
            tick: 0,
            muted_speech: muted_speech::Detector::new(),
            speaking_muted: false,
            nsi_report: network_quality::Reporter::default(),
        }
    }

    /// Advance one 1-second tick and decide every UI, Echo Bot, remote-NSI and
    /// periodic-logging action.
    ///
    /// `take_mic_signal` and `mic_recent_level` run only while a call is
    /// present; `on_echo` runs only when an outgoing call's strength is
    /// present alongside the call's mute state.
    pub(super) fn step(
        &mut self,
        snap: &CallSnapshot,
        now_ms: i64,
        take_mic_signal: impl FnOnce() -> bool,
        mic_recent_level: impl FnOnce() -> f32,
        on_echo: impl FnOnce(bool, bool, network_quality::Strength),
    ) -> TickAction {
        self.tick += 1;
        let mut speaking_muted_change = None;
        if let Some(muted) = effective_muted(snap) {
            let signal = take_mic_signal();
            if let Some((_, _, strength, _)) = snap.outgoing {
                on_echo(muted, signal, strength);
            }
            let now = self.muted_speech.report(muted, mic_recent_level());
            if now != self.speaking_muted {
                self.speaking_muted = now;
                speaking_muted_change = Some(now);
            }
        }
        let Some(strength) = displayed_strength(snap) else {
            let clear = self.speaking_muted.then_some(false);
            self.speaking_muted = false;
            return TickAction {
                speaking_muted: clear,
                keep_running: false,
                strength_name: None,
                report_level: None,
                log_audio: false,
            };
        };
        let report_level = match snap.outgoing {
            Some((_, _, _, people)) => self.nsi_report.due(strength, now_ms, people),
            None => {
                self.nsi_report = Default::default();
                None
            }
        };
        TickAction {
            speaking_muted: speaking_muted_change,
            keep_running: true,
            strength_name: Some(strength.name()),
            report_level,
            log_audio: self.tick.is_multiple_of(5),
        }
    }
}

#[cfg(test)]
#[path = "call_stats_logic_tests.rs"]
mod tests;
