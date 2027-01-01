// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Another camera, or your avatar, in the place of the call's camera while
//! it's on (TASK-1367). Whether it's on is asked of the call itself, under
//! the call slot's lock: the window hears of a turn off only once the
//! meeting has been told, and a switch that went by the window started your
//! real camera after "Turn off Avatars". Apart from the CallBackend
//! QObject, so it's unit-tested.

use std::sync::{Mutex, PoisonError};

use teams_cli::calling::call_request::OpQueue;
use teams_cli::calling::camera::AVATAR_DEVICE;

use super::lock_media::Asked;

/// What a switch needs to know and do of a call's own camera.
pub(super) trait OwnCamera {
    /// It's sending.
    fn is_on(&self) -> bool;
    /// Its recording needs our agreement first.
    fn asks(&self) -> bool;
    fn turn(&mut self, on: bool, device: Option<String>) -> anyhow::Result<()>;
}

/// `device` takes the place of the call's camera, the line unchanged.
/// Nothing starts (false) when the camera is off, when a turn off is under
/// way (`going_off`), or while the recording needs our agreement.
pub(super) fn switch_camera(
    call: &mut impl OwnCamera,
    going_off: bool,
    device: Option<String>,
) -> anyhow::Result<bool> {
    if going_off || call.asks() || !call.is_on() {
        return Ok(false);
    }
    call.turn(false, None)?;
    call.turn(true, device)?;
    Ok(true)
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

/// The videos turned on in 1:1 calls whose answer to our re-offer is still
/// out: which call (its operations' queue), and how it was turned on. The
/// camera starts only with the answer, and by then the window may have your
/// camera as the camera again, or the screen may have locked.
#[derive(Default)]
pub(super) struct WaitingStarts(Vec<(OpQueue, Start)>);

/// How a video was turned on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Start {
    /// Your avatar was your video then, not your camera.
    pub(super) avatar: bool,
    /// When, by the screen's locks.
    pub(super) asked: Asked,
    /// Our hold of its call failed since (TASK-1457): it doesn't start.
    pub(super) stays_off: bool,
}

impl WaitingStarts {
    /// Offered to the call of `queue`.
    pub(super) fn offered(&mut self, queue: &OpQueue, start: Start) {
        self.0.retain(|(q, _)| !q.same(queue));
        self.0.push((queue.clone(), start));
    }

    /// That call has answered: how it was turned on, if one waited.
    pub(super) fn answered(&mut self, queue: &OpQueue) -> Option<Start> {
        let at = self.0.iter().position(|(q, _)| q.same(queue))?;
        Some(self.0.remove(at).1)
    }

    /// One that waits for that call's answer doesn't start with it.
    pub(super) fn stays_off(&mut self, queue: &OpQueue) {
        for (_, start) in self.0.iter_mut().filter(|(q, _)| q.same(queue)) {
            start.stays_off = true;
        }
    }

    /// Whether one still waits for that call's answer.
    pub(super) fn waits_on(&self, queue: &OpQueue) -> bool {
        self.0.iter().any(|(q, _)| q.same(queue))
    }

    /// Only those whose re-offer still `waits` go on waiting: it couldn't
    /// be sent, was refused or let go, or its call is gone.
    pub(super) fn keep(&mut self, mut waits: impl FnMut(&OpQueue) -> bool) {
        self.0.retain(|(q, _)| waits(q));
    }

    pub(super) fn any(&self) -> bool {
        !self.0.is_empty()
    }
}

/// What the call's answer starts: your avatar if you turned your video on
/// with it, whatever the window has as the camera since; else `now`, the
/// camera chosen (which is your avatar if you chose it meanwhile).
pub(super) fn started_with(avatar: bool, now: Option<String>) -> Option<String> {
    if avatar {
        Some(AVATAR_DEVICE.to_string())
    } else {
        now
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    const AVATAR: &str = "ost-avatar";
    const REAL: &str = "/dev/video-yours";

    /// Turned on, with your avatar (`avatar`) or your camera.
    fn on(avatar: bool) -> Start {
        Start {
            avatar,
            ..Default::default()
        }
    }

    /// A call whose camera notes every device it opened.
    struct Call {
        running: Option<String>,
        asks: bool,
        opened: Vec<String>,
    }

    impl Call {
        fn with(device: &str) -> Self {
            Self {
                running: Some(device.into()),
                asks: false,
                opened: Vec::new(),
            }
        }
    }

    impl OwnCamera for Call {
        fn is_on(&self) -> bool {
            self.running.is_some()
        }
        fn asks(&self) -> bool {
            self.asks
        }
        fn turn(&mut self, on: bool, device: Option<String>) -> anyhow::Result<()> {
            self.running = if on { device } else { None };
            self.opened.extend(self.running.clone());
            Ok(())
        }
    }

    fn real() -> Option<String> {
        Some(REAL.into())
    }

    // "Turn off Avatars": your video goes off and the camera is yours
    // again. Two tasks wait for the slot's lock then, and either may get it
    // first. Your real camera starts in neither order, not even for a
    // moment.
    #[test]
    fn turning_avatars_off_never_starts_your_camera() {
        for off_first in [true, false] {
            let mut call = Call::with(AVATAR);
            let last = LastTurn::new();
            // Asked in the window: off, then your camera as the camera.
            last.asked(false, 7);
            let switched = if off_first {
                call.turn(false, None).unwrap();
                switch_camera(&mut call, last.is_off(7), real()).unwrap()
            } else {
                let switched = switch_camera(&mut call, last.is_off(7), real()).unwrap();
                call.turn(false, None).unwrap();
                switched
            };
            assert_eq!(
                (call.running, call.opened, switched),
                (None, vec![], false),
                "your camera started, off first: {off_first}"
            );
        }
    }

    // The recording asked and stopped the camera: a switch opens none, nor
    // while it asks and the camera hasn't stopped yet.
    #[test]
    fn a_switch_after_a_stop_for_consent_starts_nothing() {
        let mut call = Call::with(REAL);
        call.asks = true;
        switch_camera(&mut call, false, Some("/dev/video-other".into())).unwrap();
        assert!(call.opened.is_empty(), "switched while the recording asks");
        call.turn(false, None).unwrap();
        for asks in [true, false] {
            call.asks = asks;
            switch_camera(&mut call, false, real()).unwrap();
            assert!(
                call.running.is_none() && call.opened.is_empty(),
                "a stopped camera started, asks: {asks}"
            );
        }
    }

    // While it's on, a switch works: your avatar for your camera, and back;
    // also after the camera was off and on again, and in the next call when
    // the last one ended with it off.
    #[test]
    fn a_switch_while_the_camera_is_on_works_both_ways() {
        let last = LastTurn::new();
        let mut call = Call::with(REAL);
        for device in [AVATAR, REAL] {
            assert!(switch_camera(&mut call, last.is_off(1), Some(device.into())).unwrap());
            assert_eq!(call.running.as_deref(), Some(device));
        }
        last.asked(false, 1);
        assert!(last.is_off(1));
        last.asked(true, 1);
        let switched = switch_camera(&mut call, last.is_off(1), Some(AVATAR.into())).unwrap();
        assert!(switched, "not switched though it's on again");
        last.asked(false, 1);
        let mut next = Call::with(REAL);
        switch_camera(&mut next, last.is_off(2), Some(AVATAR.into())).unwrap();
        assert_eq!(
            next.opened,
            [AVATAR],
            "the last call's turn off holds the next"
        );
    }

    // A 1:1 call's camera starts only once the call has answered our
    // re-offer. Turned on with your avatar, it's your avatar that starts,
    // though Camera's flyout, opened meanwhile, made your camera the camera
    // again; turned on with your camera, it's the one chosen by then.
    #[test]
    fn the_answer_starts_the_video_you_turned_on() {
        let (call, other) = (OpQueue::default(), OpQueue::default());
        let mut starts = WaitingStarts::default();
        starts.offered(&call, on(true));
        assert_eq!(
            started_with(starts.answered(&call) == Some(on(true)), real()).as_deref(),
            Some(AVATAR_DEVICE),
            "your camera started"
        );
        // Answered once: the next one is its own.
        starts.offered(&call, on(false));
        assert_eq!(
            started_with(starts.answered(&call) == Some(on(true)), real()),
            real()
        );
        let avatar = Some(AVATAR_DEVICE.to_string());
        assert_eq!(
            started_with(false, avatar.clone()),
            avatar,
            "your avatar, chosen meanwhile, didn't start"
        );
        // Another call's answer takes nothing of this one's.
        starts.offered(&call, on(true));
        starts.offered(&other, on(false));
        assert_eq!(starts.answered(&other), Some(on(false)));
        assert_eq!(starts.answered(&call), Some(on(true)));
    }

    // Nothing waits any more once the re-offer came to nothing (it couldn't
    // be sent, the call refused it or is gone), and one that still waits
    // isn't touched by that.
    #[test]
    fn a_start_that_came_to_nothing_leaves_nothing_behind() {
        let (gone, waits) = (OpQueue::default(), OpQueue::default());
        let mut starts = WaitingStarts::default();
        assert!(!starts.any());
        starts.offered(&gone, on(true));
        starts.offered(&waits, on(true));
        starts.keep(|q| q.same(&waits));
        assert!(starts.any());
        assert_eq!(starts.answered(&gone), None, "kept for a call that's gone");
        assert!(
            starts.answered(&waits).is_some(),
            "forgotten though it waits"
        );
        assert!(!starts.any());
    }

    // The app goes by these: the turn is noted as it's asked, the switch
    // looks under the slot's lock, and neither way in asks the window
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
        let backend = include_str!("backend.rs");
        in_order(
            body(calling, "    pub fn toggle_camera(", "\n    }\n"),
            &[
                "LAST_CAMERA_TURN.asked(on, generation);",
                "let start = camera_switch::Start {",
                "avatar: ost_vfx::avatar::active(),",
                "runtime().spawn(async move {",
                "let device = if ost_vfx::avatar::active() {",
                "c.set_camera(on, device)",
                // Kept with the re-offer, before it's sent; not over the one
                // that waits when this one couldn't be made.
                "Reoffer::Camera(on)",
                "if on && !op.is_failed() {",
                "slot.camera_starts.offered(queue, start);",
            ],
        );
        in_order(
            body(calling, "pub(crate) async fn reoffer_reply(", "\n}\n"),
            &[
                "slot.camera_starts.answered(&queue)",
                "take_reoffer_answer(",
                "Ok(ReofferStep::StartCamera) if blocked =>",
                "Ok(ReofferStep::StartCamera) => {",
                "camera_switch::started_with(start.avatar, camera_device())",
                "c.set_camera(true, device)",
            ],
        );
        // Every holder of the slot lets go of what waits no more.
        in_order(
            body(backend, "impl Drop for CallSlotGuard<'_> {", "\n}\n"),
            &[
                "end_camera_starts_that_wait_no_more(&mut self.0);",
                "CAMERA_START_WAITS.store(self.0.camera_starts.any(), Ordering::SeqCst);",
            ],
        );
        // Your camera takes your avatar's place only in a video the window
        // shows on.
        in_order(
            body(calling, "    pub fn set_avatar_camera(", "\n    }\n"),
            &[
                "if !on && !*self.call_camera_on() {",
                "return;",
                "runtime().spawn(switch_call_camera(None));",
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
            body(backend, "async fn switch_call_camera(", "\n}\n"),
            &[
                "call_slot().lock().await;",
                "LAST_CAMERA_TURN.is_off(call_generation());",
                "let device = if ost_vfx::avatar::active() {",
                "camera_switch::switch_camera(&mut call, going_off, device.clone())",
            ],
        );
        for (way, spawned) in [
            (
                "    pub fn set_avatar_camera(",
                "runtime().spawn(switch_call_camera(None));",
            ),
            (
                "    pub fn set_camera_device(",
                "runtime().spawn(switch_call_camera(Some(path)));",
            ),
        ] {
            let way = body(calling, way, "\n    }\n");
            // (It may only hold your camera back, as above.)
            let way = way.replace("if !on && !*self.call_camera_on() {", "");
            assert!(way.contains(spawned), "{way}");
            assert!(
                !way.contains("call_camera_on()"),
                "goes by the window: {way}"
            );
            assert!(!way.contains("set_camera(true"), "{way}");
        }
    }
}
