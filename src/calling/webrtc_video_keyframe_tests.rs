// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! When the video sender makes keyframes (TASK-0922): at the start, on a
//! request, and otherwise only at a safety interval that is long on a 1:1
//! line that resends.

use super::*;
use std::time::{Duration, Instant};

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn a_resending_one_to_one_line_puts_a_keyframe_every_10_s_the_rest_every_2_s() {
    assert_eq!(keyframe_period(30, true), 300);
    assert_eq!(keyframe_period(15, true), 150);
    assert_eq!(keyframe_period(30, false), 60);
    assert_eq!(keyframe_period(0, false), 2);
}

#[test]
fn a_burst_of_requests_is_answered_with_one_keyframe() {
    let t0 = Instant::now();
    let mut g = KeyframeGate::default();
    assert!(g.answer(t0, true), "the first is answered");
    assert!(!g.answer(t0 + ms(200), true));
    assert!(!g.answer(t0 + ms(400), true));
    // Past the window of the keyframe made for the first: answered again,
    // as the receiver may have lost it.
    assert!(g.answer(t0 + ms(600), true));
    assert!(!g.answer(t0 + ms(800), true));
    assert!(g.answer(t0 + ms(5000), true), "a later one at once");
}

#[test]
fn a_meetings_requests_are_all_answered() {
    let t0 = Instant::now();
    let mut g = KeyframeGate::default();
    for i in 0..5 {
        assert!(g.answer(t0 + ms(i * 50), false), "request {i}");
    }
}

/// A sender on a line made as a call makes it, fed 30 fps of a moving
/// picture; what it sent comes out as access units.
struct Rig {
    keyframe: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    frames: Option<mpsc::Sender<super::super::camera::YuvFrame>>,
    packets: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    thread: Option<std::thread::JoinHandle<()>>,
    depacketizer: Depacketizer,
    shift: u8,
}

const W: u32 = 128;
const H: u32 = 96;

impl Rig {
    fn new(meeting: bool, resending: bool, repeat: Option<Duration>) -> Self {
        let (frames, rx) = mpsc::channel();
        let (tx, packets) = tokio::sync::mpsc::unbounded_channel();
        let line = RtpLine::new(0x1234_5678);
        line.set_resending(resending);
        let keyframe = Arc::new(AtomicBool::new(true));
        let stop = Arc::new(AtomicBool::new(false));
        let (k, s) = (keyframe.clone(), stop.clone());
        let cfg = SendConfig {
            fps: 30,
            kbps: 300,
            preview: None,
            repeat,
            health: super::super::call_health::Kind::ShareSend,
            effects: false,
        };
        let thread = std::thread::spawn(move || {
            send_loop(
                rx,
                RtpOut {
                    tx,
                    pt: 102,
                    line,
                    bwe: None,
                },
                &s,
                &k,
                cfg,
                Some(SendControl::for_call(meeting)),
            );
        });
        Self {
            keyframe,
            stop,
            frames: Some(frames),
            packets,
            thread: Some(thread),
            depacketizer: Depacketizer::default(),
            shift: 0,
        }
    }

    /// Feed one frame, then wait a frame time.
    fn frame(&mut self) {
        self.shift = self.shift.wrapping_add(3);
        let mut data = vec![128u8; (W * H * 3 / 2) as usize];
        for y in 0..H as usize {
            for x in 0..W as usize {
                data[y * W as usize + x] = ((x * 2) as u8).wrapping_add(self.shift);
            }
        }
        let f = super::super::camera::YuvFrame {
            width: W,
            height: H,
            data,
        };
        self.frames.as_ref().unwrap().send(f).unwrap();
        std::thread::sleep(ms(34));
    }

    fn run(&mut self, d: Duration) {
        let end = Instant::now() + d;
        while Instant::now() < end {
            self.frame();
        }
    }

    /// Keyframes (access units) sent since the last call.
    fn keyframes(&mut self) -> usize {
        let mut n = 0;
        while let Ok(p) = self.packets.try_recv() {
            let v = VideoPacket {
                payload: p[12..].to_vec(),
                marker: p[1] & 0x80 != 0,
                seq: u16::from_be_bytes([p[2], p[3]]),
                timestamp: 0,
                ssrc: 1,
            };
            if let Output::AccessUnit(_, true) = self.depacketizer.push(&v) {
                n += 1;
            }
        }
        n
    }

    /// Ask for a keyframe and give the sender a few frames to make it.
    fn ask(&mut self) {
        self.keyframe.store(true, Ordering::Relaxed);
        self.run(ms(100));
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.frames = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[test]
fn a_resending_line_makes_no_keyframe_over_a_long_stretch_without_a_request() {
    let mut rig = Rig::new(false, true, None);
    rig.run(ms(3500));
    // The start's, and not one more: a 2 s interval would have made one.
    assert_eq!(rig.keyframes(), 1);
    // A request gives one at once.
    rig.ask();
    assert_eq!(rig.keyframes(), 1);
}

#[test]
fn a_meeting_and_a_line_without_rtx_keep_a_keyframe_every_2_s() {
    for (meeting, resending) in [(true, true), (false, false)] {
        let mut rig = Rig::new(meeting, resending, None);
        rig.run(ms(3500));
        assert!(rig.keyframes() >= 2, "meeting {meeting} rtx {resending}");
    }
}

#[test]
fn a_burst_of_requests_on_a_one_to_one_line_gets_one_keyframe() {
    let mut rig = Rig::new(false, true, None);
    rig.run(ms(500));
    rig.keyframes();
    for _ in 0..3 {
        rig.ask();
    }
    // Three requests 100 ms apart, within the window of the first's
    // keyframe.
    assert_eq!(rig.keyframes(), 1);
}

#[test]
fn a_meetings_new_viewer_request_is_always_answered() {
    let mut rig = Rig::new(true, false, None);
    rig.run(ms(300));
    rig.keyframes();
    for _ in 0..3 {
        rig.ask();
    }
    assert_eq!(rig.keyframes(), 3);
}

#[test]
fn a_still_screen_is_repeated_and_a_request_still_gets_a_keyframe() {
    let mut rig = Rig::new(false, true, Some(ms(300)));
    rig.frame();
    // No new frames: the last picture goes again.
    std::thread::sleep(ms(1500));
    assert_eq!(rig.keyframes(), 1, "the repeats are not keyframes");
    let mut after = 0;
    rig.keyframe.store(true, Ordering::Relaxed);
    std::thread::sleep(ms(700));
    while let Ok(p) = rig.packets.try_recv() {
        after += usize::from(p.len() > 12);
    }
    assert!(after > 0, "the repeat after a request is sent");
}
