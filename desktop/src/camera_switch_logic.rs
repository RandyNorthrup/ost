// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Another camera, or your avatar, in the place of the call's camera while
//! it's on (TASK-1367). Whether it's on is asked of the call itself, under
//! the call slot's lock: the window hears of a turn off only once the
//! meeting has been told, and a switch that went by the window started your
//! real camera after "Turn off Avatars". Apart from the CallBackend
//! QObject, so it's unit-tested.

use std::sync::{Mutex, PoisonError};

/// What a switch needs to know and do of a call's own camera.
pub(super) trait OwnCamera {
    /// It's sending.
    fn is_on(&self) -> bool;
    fn turn(&mut self, on: bool, device: Option<String>) -> anyhow::Result<()>;
}

/// What a camera switch (another camera, the avatar) did under the slot's
/// lock.
#[derive(Debug)]
pub(super) enum Switched {
    /// No call to switch.
    NoCall,
    /// The call's camera is off, or its turn off is under way: nothing
    /// started.
    Off,
    /// The call's recording consent is asked (TASK-1200): a camera that was
    /// on stopped and the new one didn't start.
    HeldBack,
    /// Stopped and started again with the new one. An error: it didn't
    /// start, and the camera is off; the window follows with its own turn
    /// off, as nothing here starts a camera that is off.
    Done(anyhow::Result<()>),
}

/// `device` takes the place of the call's camera, the line unchanged:
/// stopped, then started again only while your meeting policy lets it
/// (`allowed`). Nothing starts while a turn off is under way (`going_off`),
/// while the recording consent gate says no (`blocked`, which its caller
/// asks: this decides nothing about a recording), or when the camera is
/// off.
pub(super) fn switch(
    call: &mut impl OwnCamera,
    going_off: bool,
    blocked: bool,
    device: Option<String>,
    allowed: impl FnOnce() -> anyhow::Result<()>,
) -> Switched {
    if going_off {
        return Switched::Off;
    }
    if blocked {
        if let Err(e) = call.turn(false, None) {
            tracing::info!("camera: {}", super::short_error(&e));
        }
        tracing::info!("camera switch held back: recording consent asked");
        return Switched::HeldBack;
    }
    if !call.is_on() {
        return Switched::Off;
    }
    Switched::Done(
        call.turn(false, None)
            .and_then(|()| allowed())
            .and_then(|()| call.turn(true, device)),
    )
}

/// Whether the camera's turn asked last was one off, and in which call
/// (its generation). Noted as it's asked, before its work waits for the
/// slot's lock, so a switch that gets the lock first knows it too.
#[derive(Default)]
pub(super) struct LastTurn(Mutex<Option<u64>>);

impl LastTurn {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    /// A turn is asked in the call `generation`.
    pub(super) fn asked(&self, on: bool, generation: u64) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = (!on).then_some(generation);
    }

    /// The camera of the call `generation` is off, or going off.
    pub(super) fn is_off(&self, generation: u64) -> bool {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) == Some(generation)
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const AVATAR: &str = "ost-avatar";
    const REAL: &str = "/dev/video-yours";

    /// Another app has this one: it doesn't start.
    const BUSY: &str = "/dev/video-busy";

    /// A call whose camera notes every device it opened.
    struct Call {
        running: Option<String>,
        opened: Vec<String>,
    }

    impl Call {
        fn with(device: &str) -> Self {
            Self {
                running: Some(device.into()),
                opened: Vec::new(),
            }
        }
    }

    impl OwnCamera for Call {
        fn is_on(&self) -> bool {
            self.running.is_some()
        }
        fn turn(&mut self, on: bool, device: Option<String>) -> anyhow::Result<()> {
            if on && device.as_deref() == Some(BUSY) {
                anyhow::bail!("in use by another app");
            }
            self.running = if on { device } else { None };
            self.opened.extend(self.running.clone());
            Ok(())
        }
    }

    fn real() -> Option<String> {
        Some(REAL.into())
    }

    fn switch_to(call: &mut Call, going_off: bool, blocked: bool, device: &str) -> Switched {
        switch(call, going_off, blocked, Some(device.into()), || Ok(()))
    }

    // "Turn off Avatars": your video goes off and the camera is yours
    // again. Two tasks wait for the slot's lock then, and either may get it
    // first. Your real camera starts in neither order, not even for a
    // moment; nor does a recording that asks just then put its question
    // ("Yes" to it would turn your real camera on).
    #[test]
    fn turning_avatars_off_never_starts_your_camera() {
        for (off_first, blocked) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut call = Call::with(AVATAR);
            let last = LastTurn::new();
            // Asked in the window: off, then your camera as the camera.
            last.asked(false, 7);
            if off_first {
                call.turn(false, None).unwrap();
            }
            let switched = switch(&mut call, last.is_off(7), blocked, real(), || Ok(()));
            if !off_first {
                call.turn(false, None).unwrap();
            }
            assert!(
                matches!(switched, Switched::Off),
                "off first: {off_first}, a recording asks: {blocked}: {switched:?}"
            );
            assert_eq!(
                (call.running, call.opened),
                (None, vec![]),
                "your camera started, off first: {off_first}, a recording asks: {blocked}"
            );
        }
    }

    // Your video is off: choosing a camera, or your avatar, for later
    // starts nothing.
    #[test]
    fn a_switch_with_the_camera_off_starts_nothing() {
        for device in [REAL, AVATAR] {
            let mut call = Call::with(REAL);
            call.turn(false, None).unwrap();
            let switched = switch_to(&mut call, false, false, device);
            assert!(matches!(switched, Switched::Off), "{switched:?}");
            assert!(call.running.is_none() && call.opened.is_empty(), "{device}");
        }
    }

    // The consent gate says no (consent_blocks, asked by the caller): a
    // camera still on stops and none starts; one stopped already stays so.
    #[test]
    fn a_switch_the_consent_gate_blocks_stops_the_camera_and_starts_nothing() {
        for on in [true, false] {
            let mut call = Call::with(REAL);
            if !on {
                call.turn(false, None).unwrap();
            }
            let switched = switch_to(&mut call, false, true, "/dev/video-other");
            assert!(matches!(switched, Switched::HeldBack), "{switched:?}");
            assert!(call.running.is_none(), "left on while the recording asks");
            assert!(call.opened.is_empty(), "started while the recording asks");
        }
    }

    // Your meeting policy turned video off since: the camera stops, the
    // other doesn't start.
    #[test]
    fn a_switch_the_policy_refuses_starts_nothing() {
        let mut call = Call::with(REAL);
        let switched = switch(&mut call, false, false, Some(AVATAR.into()), || {
            Err(anyhow::anyhow!("off by policy"))
        });
        assert!(matches!(switched, Switched::Done(Err(_))), "{switched:?}");
        assert!(call.running.is_none() && call.opened.is_empty());
    }

    // While it's on, a switch works: your avatar for your camera, and back;
    // also after the camera was off and on again, and in the next call when
    // the last one ended with it off.
    #[test]
    fn a_switch_while_the_camera_is_on_works_both_ways() {
        let last = LastTurn::new();
        let mut call = Call::with(REAL);
        for device in [AVATAR, REAL] {
            let switched = switch_to(&mut call, last.is_off(1), false, device);
            assert!(matches!(switched, Switched::Done(Ok(()))), "{switched:?}");
            assert_eq!(call.running.as_deref(), Some(device));
        }
        last.asked(false, 1);
        assert!(last.is_off(1));
        last.asked(true, 1);
        let switched = switch_to(&mut call, last.is_off(1), false, AVATAR);
        assert!(
            matches!(switched, Switched::Done(Ok(()))),
            "not switched though it's on again: {switched:?}"
        );
        last.asked(false, 1);
        let mut next = Call::with(REAL);
        switch_to(&mut next, last.is_off(2), false, AVATAR);
        assert_eq!(
            next.opened,
            [AVATAR],
            "the last call's turn off holds the next"
        );
    }

    // The camera chosen doesn't start: your video is off then, in the call
    // and (its own turn off) in the window. Choosing the one before starts
    // nothing by itself, before the window's turn off or after it; your
    // click does, and from then on a switch works again.
    #[test]
    fn a_switch_that_fails_turns_your_video_off_until_you_turn_it_on() {
        for window_first in [true, false] {
            let last = LastTurn::new();
            let mut call = Call::with(REAL);
            let failed = switch_to(&mut call, last.is_off(3), false, BUSY);
            assert!(matches!(failed, Switched::Done(Err(_))), "{failed:?}");
            assert!(!call.is_on());
            // (camera_switch_failed's turn off.)
            if window_first {
                last.asked(false, 3);
            }
            let chosen = switch_to(&mut call, last.is_off(3), false, REAL);
            assert!(matches!(chosen, Switched::Off), "{chosen:?}");
            assert!(call.opened.is_empty(), "started by itself");
            last.asked(false, 3);
            call.turn(false, None).unwrap();
            // The Camera button.
            last.asked(true, 3);
            call.turn(true, real()).unwrap();
            let avatar = switch_to(&mut call, last.is_off(3), false, AVATAR);
            assert!(matches!(avatar, Switched::Done(Ok(()))), "{avatar:?}");
            assert_eq!(call.opened, [REAL, AVATAR]);
        }
    }

    // The app goes by these: the turn is noted as it's asked, the switch
    // looks under the slot's lock, and neither way in lets the window say
    // whether the camera is on. (Read in the source: the CallBackend is a
    // QObject of a running Qt application.)
    #[test]
    fn the_app_asks_the_call_not_the_window() {
        fn body<'a>(src: &'a str, start: &str, end: &str) -> &'a str {
            let from = &src[src.find(start).unwrap_or_else(|| panic!("no {start}"))..];
            &from[..from.find(end).unwrap()]
        }
        fn in_order(text: &str, steps: &[&str]) {
            let mut from = 0;
            for step in steps {
                let at = text[from..].find(step);
                from += at.unwrap_or_else(|| panic!("missing, or too early: {step}")) + step.len();
            }
        }
        let calling = include_str!("backend_calling.rs");
        in_order(
            body(calling, "    pub fn toggle_camera(", "\n    }\n"),
            &[
                "LAST_CAMERA_TURN.asked(on, generation);",
                "runtime().spawn(async move {",
                "CameraClick::Turn => {}",
                "let device = if ost_vfx::avatar::active() {",
                "c.set_camera(on, device)",
            ],
        );
        in_order(
            body(calling, "    pub fn turn_off_avatar(", "\n    }\n"),
            &[
                "self.as_mut().toggle_camera();",
                "self.set_avatar_camera(false);",
            ],
        );
        in_order(
            body(calling, "\nfn switch_call_camera(", "\n}\n"),
            &[
                "let shown_on = calling::call_camera_on();",
                "call_slot().lock().await;",
                "LAST_CAMERA_TURN.is_off(call_generation());",
                "let device = if ost_vfx::avatar::active() {",
                "match switch_camera(&mut guard, going_off, device.clone()) {",
                "Switched::Done(Err(e)) => camera_switch_failed(&qt, generation, e),",
                // The window's word is for the question, nothing else.
                "Switched::HeldBack if shown_on => camera_held_back(&qt, generation),",
                "Switched::HeldBack | Switched::Off | Switched::NoCall => {}",
            ],
        );
        // One that failed: off in the window too, with the words for it.
        in_order(
            body(calling, "\nfn camera_switch_failed(", "\n}\n"),
            &[
                "if call_generation() != generation {",
                "if calling::call_camera_on() && !LAST_CAMERA_TURN.is_off(generation) {",
                "this.as_mut().toggle_camera();",
                "this.camera_start_failed(&e);",
            ],
        );
        let switch = body(calling, "\nfn switch_call_camera(", "\n}\n");
        assert_eq!(switch.matches("shown_on").count(), 2, "{switch}");
        in_order(
            body(include_str!("backend.rs"), "\nfn switch_camera(", "\n}\n"),
            &[
                "let blocked = consent_blocks(slot);",
                "camera_switch::switch(",
                "going_off,",
                "blocked,",
                "calling::video_allowed_now,",
            ],
        );
        for (way, asked) in [
            (
                "    pub fn set_avatar_camera(",
                "switch_call_camera(self.qt_thread(), None);",
            ),
            (
                "    pub fn set_camera_device(",
                "switch_call_camera(self.qt_thread(), Some(path));",
            ),
        ] {
            let way = body(calling, way, "\n    }\n");
            assert!(way.contains(asked), "{way}");
            assert!(
                !way.contains("call_camera_on()"),
                "goes by the window: {way}"
            );
            assert!(!way.contains("set_camera(true"), "{way}");
        }
    }
}
