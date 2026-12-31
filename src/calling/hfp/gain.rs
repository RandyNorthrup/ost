// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Whose a headset microphone's gain is: OST's own mute zeroes it and
//! PipeWire tells that back like the headset's own mute, some time later.
//! OST keeps what it has asked for. What comes back is the person's press
//! only when it is neither that nor one of OST's own changes still on its
//! way, and the last press wins. In doubt the microphone stays shut.

use std::time::{Duration, Instant};

/// How long a change of OST's own is waited for before the next one goes,
/// and a zero gain is taken for OST's own. (A gain turned up by OST is its
/// own however late it's told: taken for a press, it would open the
/// microphone after a mute.)
const ON_ITS_WAY: Duration = Duration::from_secs(1);

/// One headset microphone's gain, as PipeWire tells it and as OST wants it.
#[derive(Debug, Clone, Default)]
pub(super) struct Gain {
    /// Its channels' volumes, as told last (empty: not yet).
    volumes: Vec<f32>,
    /// The last ones above zero: what turning it up again sets.
    loud: Vec<f32>,
    /// Whether you're muted in the call, by the last word of the app or the
    /// headset (`None`: no call).
    muted: Option<bool>,
    /// OST sets this microphone's gain: it's the call's, and was muted in
    /// it.
    driven: bool,
    /// OST's own change that hasn't been told back: to zero or up, and when
    /// it was sent. One at a time.
    sent: Option<(bool, Instant)>,
    /// A gain OST turned up hasn't been told back.
    up_owed: bool,
    /// OST turned it up for this unmute already. Still at zero then, the
    /// headset may have muted right after: only your next unmute tries again.
    up_tried: bool,
    /// It's at zero because OST set it so.
    own_zero: bool,
}

impl Gain {
    /// At zero or not (`None`: not told yet).
    pub(super) fn zero(&self) -> Option<bool> {
        (!self.volumes.is_empty()).then(|| self.volumes.iter().all(|v| *v <= 0.0))
    }

    pub(super) fn volumes(&self) -> &[f32] {
        &self.volumes
    }

    /// The app's mute, noted as it changes and before anything is sent
    /// (`None`: the call is over).
    pub(super) fn app_mute(&mut self, muted: Option<bool>) {
        if self.muted != muted {
            self.up_tried = false;
        }
        self.muted = muted;
    }

    /// Whether OST sets this microphone's gain from now on. Let go, only a
    /// zero of OST's own is taken back.
    pub(super) fn drive(&mut self, on: bool) {
        self.driven = on;
    }

    /// What PipeWire tells of it now: the person's mute or unmute in it, if
    /// any.
    pub(super) fn told(&mut self, volumes: Vec<f32>, now: Instant) -> Option<bool> {
        let was = self.zero();
        self.volumes = volumes;
        let zero = self.zero()?;
        if !zero {
            self.loud.clone_from(&self.volumes);
        }
        super::gain_mute_change(was, zero)?;
        let sent = self.sent.filter(|(z, _)| *z == zero);
        let ours = if zero {
            sent.is_some_and(|(_, at)| now.duration_since(at) < ON_ITS_WAY)
        } else {
            std::mem::take(&mut self.up_owed)
        };
        self.own_zero = zero && sent.is_some();
        if sent.is_some() {
            self.sent = None;
        }
        if ours || self.muted == Some(zero) {
            return None;
        }
        // The last word until the app has its own: a press right after this
        // one counts too.
        if self.muted.is_some() {
            self.muted = Some(zero);
        }
        Some(zero)
    }

    /// The volumes to set now, if any: one change of OST's own at a time,
    /// the next one follows once PipeWire has told the last.
    pub(super) fn due(&self, now: Instant) -> Option<Vec<f32>> {
        if (self.sent).is_some_and(|(_, at)| now.duration_since(at) < ON_ITS_WAY) {
            return None;
        }
        let up = match (self.zero()?, self.muted) {
            (false, muted) => {
                return (self.driven && muted == Some(true)).then(|| vec![0.0; self.volumes.len()]);
            }
            (true, muted) if self.driven => muted == Some(false),
            // Not OST's any more: only its own zero goes back.
            (true, _) => self.own_zero,
        };
        (up && !self.up_tried && !self.loud.is_empty()).then(|| self.loud.clone())
    }

    /// `volumes` are on their way to PipeWire: what comes back of them is
    /// nobody's press.
    pub(super) fn sending(&mut self, volumes: &[f32], now: Instant) {
        let zero = volumes.iter().all(|v| *v <= 0.0);
        self.sent = Some((zero, now));
        self.up_owed |= !zero;
        self.up_tried = !zero;
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Debug, Clone, Copy)]
    enum Step {
        /// The window: mute, unmute, the call's end.
        Mute,
        Unmute,
        HangUp,
        /// PipeWire tells the oldest of OST's changes, if one is on its way.
        Told,
        /// PipeWire doesn't tell it: something else changed the gain since.
        Lost,
        /// The headset's own change (its mute is 0.0).
        Headset(f32),
        /// Milliseconds go by.
        Later(u64),
    }
    use Step::*;

    /// A call with a headset at 0.8, unmuted, and an app that follows it.
    struct Call {
        gain: Gain,
        now: Instant,
        on_the_way: VecDeque<Vec<f32>>,
        app: Option<bool>,
        driven: bool,
        presses: Vec<bool>,
    }

    impl Call {
        fn after(steps: &[Step]) -> Call {
            let mut call = Call {
                gain: Gain::default(),
                now: Instant::now(),
                on_the_way: VecDeque::new(),
                app: None,
                driven: false,
                presses: Vec::new(),
            };
            call.told(vec![0.8]);
            call.app_mute(Some(false));
            for step in steps {
                match *step {
                    Mute => call.app_mute(Some(true)),
                    Unmute => call.app_mute(Some(false)),
                    HangUp => call.app_mute(None),
                    Told => {
                        if let Some(volumes) = call.on_the_way.pop_front() {
                            call.told(volumes);
                        }
                    }
                    Lost => drop(call.on_the_way.pop_front()),
                    Headset(volume) => call.told(vec![volume]),
                    Later(ms) => call.now += Duration::from_millis(ms),
                }
            }
            call
        }

        fn app_mute(&mut self, muted: Option<bool>) {
            self.app = muted;
            self.gain.app_mute(muted);
            self.driven = muted.is_some() && (self.driven || muted == Some(true));
            self.gain.drive(self.driven);
            self.send();
        }

        fn told(&mut self, volumes: Vec<f32>) {
            let press = self.gain.told(volumes, self.now);
            self.send();
            if let Some(muted) = press.filter(|_| self.app.is_some()) {
                self.presses.push(muted);
                self.app_mute(Some(muted));
            }
        }

        fn send(&mut self) {
            if let Some(volumes) = self.gain.due(self.now) {
                self.gain.sending(&volumes, self.now);
                self.on_the_way.push_back(volumes);
            }
        }
    }

    /// Every order PipeWire may tell the changes in: which of them are the
    /// person's presses, and what the call and the headset end at.
    #[test]
    fn the_last_press_wins_in_every_order_the_gain_is_told() {
        let (up, zero) = (0.8, 0.0);
        let (on, off) = (Some(false), Some(true));
        // (what happens, the steps, the presses, the call's mute, the gain)
        type Order<'a> = (&'a str, &'a [Step], &'a [bool], Option<bool>, f32);
        #[rustfmt::skip]
        let orders: &[Order<'_>] = &[
            ("OST's own mute", &[Mute, Told], &[], off, zero),
            ("and its unmute", &[Mute, Told, Unmute, Told], &[], on, up),
            // The microphone never opens after a mute.
            ("unmute then mute at once", &[Mute, Told, Unmute, Mute, Told, Told], &[], off, zero),
            ("unmute then mute, told seconds later", &[Mute, Told, Unmute, Later(5000), Mute, Later(5000), Told, Told], &[], off, zero),
            ("a short push-to-talk tap", &[Mute, Told, Unmute, Later(80), Mute, Told, Told], &[], off, zero),
            ("two short taps of push-to-talk", &[Mute, Told, Unmute, Mute, Unmute, Mute, Told, Told], &[], off, zero),
            ("a gain at zero told late, in doubt", &[Mute, Unmute, Later(1500), Told], &[true], off, zero),
            // Unmuted means you're heard.
            ("mute then unmute at once", &[Mute, Unmute, Told, Told], &[], on, up),
            ("the headset's mute, unmuted in the window", &[Headset(0.0), Unmute, Told], &[true], on, up),
            ("a gain set at the headset comes back", &[Headset(0.3), Mute, Told, Unmute, Told], &[], on, 0.3),
            // The headset's own presses all count.
            ("the headset's mute and unmute", &[Headset(0.0), Headset(0.6)], &[true, false], on, 0.6),
            ("unmuted and muted again there after OST's mute", &[Mute, Told, Headset(0.6), Headset(0.0)], &[false, true], off, zero),
            ("muted there once OST's unmute is told", &[Mute, Told, Unmute, Told, Headset(0.0)], &[true], off, zero),
            ("unmuted there, muted in the window", &[Mute, Told, Headset(0.6), Mute, Told], &[false], off, zero),
            ("the headset's button while our mute is out", &[Mute, Headset(0.0), Told], &[], off, zero),
            ("the headset's button while our unmute is out", &[Mute, Told, Unmute, Headset(0.6), Told], &[], on, up),
            ("its button twice while our mute is out, in doubt", &[Mute, Headset(0.0), Headset(0.6), Told], &[false, true], off, zero),
            ("our unmute and its mute told as one, in doubt", &[Mute, Told, Unmute, Lost, Later(5000), Unmute], &[], on, zero),
            ("and your next unmute turns it up", &[Mute, Told, Unmute, Lost, Later(5000), Mute, Unmute, Told], &[], on, up),
            // After the call only OST's own zero goes back.
            ("the call ends muted by OST", &[Mute, Told, HangUp, Told], &[], None, up),
            ("it ends before the gain is told", &[Mute, HangUp, Told, Told], &[], None, up),
            ("it ends muted at the headset", &[Headset(0.0), HangUp], &[true], None, zero),
            ("the headset's zero from before the call", &[HangUp, Headset(0.0), Unmute], &[], on, zero),
        ];
        for (what, steps, presses, app, gain) in orders {
            let call = Call::after(steps);
            assert_eq!(call.presses, *presses, "{what}: the presses");
            assert_eq!(call.app, *app, "{what}: the call");
            assert_eq!(call.gain.volumes(), [*gain], "{what}: the gain");
            assert!(call.on_the_way.is_empty(), "{what}: still on its way");
        }
    }

    /// Presses at the headset follow each other faster than the app does:
    /// each counts, and OST sets nothing against the last one meanwhile.
    #[test]
    fn presses_count_before_the_app_has_followed() {
        let mut call = Call::after(&[Mute, Told]);
        for (volume, press) in [(0.6, Some(false)), (0.0, Some(true)), (0.6, Some(false))] {
            assert_eq!(call.gain.told(vec![volume], call.now), press, "{volume}");
            assert_eq!(call.gain.due(call.now), None, "set against {volume}");
        }
    }

    /// One change at a time; one PipeWire never tells holds up the next for
    /// a second only.
    #[test]
    fn a_change_that_is_never_told_holds_nothing_up_for_long() {
        let call = Call::after(&[Mute, Unmute, Mute]);
        assert_eq!(call.on_the_way, [[0.0]]);
        let call = Call::after(&[Mute, Later(1000), Mute]);
        assert_eq!(call.on_the_way, [[0.0], [0.0]]);
    }
}
