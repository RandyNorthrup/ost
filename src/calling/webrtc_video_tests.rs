// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The video sender's loop fed synthetic frames (no camera), its RTP
//! decoded back through the receiver's thread, and the receiver's
//! keyframe and implicit-mask paths.

use super::*;
use std::time::{Duration, Instant};

const W: u32 = 64;
const H: u32 = 48;

/// An I420 frame: a diagonal luma ramp shifted by `n`, grey chroma.
fn frame(n: u8, w: u32, h: u32) -> super::super::camera::YuvFrame {
    let (wu, hu) = (w as usize, h as usize);
    let mut data = vec![128u8; wu * hu * 3 / 2];
    for y in 0..hu {
        for x in 0..wu {
            data[y * wu + x] = ((x + y) as u8).wrapping_mul(2).wrapping_add(n);
        }
    }
    super::super::camera::YuvFrame {
        width: w,
        height: h,
        data,
    }
}

const TEST_CFG: SendConfig = SendConfig {
    fps: 15,
    kbps: 300,
    preview: Some("test-video-preview"),
    repeat: Some(Duration::from_millis(300)),
    health: super::super::call_health::Kind::VideoSend,
    effects: false,
    fill: false,
    avatar: false,
};

/// The sender's loop on its own thread, as the camera's sender runs it.
struct Sender {
    frames: Option<mpsc::SyncSender<super::super::camera::YuvFrame>>,
    out: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    stop: Arc<AtomicBool>,
    keyframe: Arc<AtomicBool>,
    control: Arc<SendControl>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn start_sender(cfg: SendConfig, ssrc: u32) -> Sender {
    let (ftx, frx) = mpsc::sync_channel(4);
    let (otx, out) = tokio::sync::mpsc::unbounded_channel();
    let stop = Arc::new(AtomicBool::new(false));
    let keyframe = Arc::new(AtomicBool::new(true));
    let control = Arc::new(SendControl::default());
    let thread = {
        let (stop, keyframe, control) = (stop.clone(), keyframe.clone(), control.clone());
        std::thread::spawn(move || {
            send_loop(
                frx,
                RtpOut {
                    tx: otx,
                    pt: 107,
                    line: RtpLine::new(ssrc),
                },
                &stop,
                &keyframe,
                cfg,
                Some(control),
            );
        })
    };
    Sender {
        frames: Some(ftx),
        out,
        stop,
        keyframe,
        control,
        thread: Some(thread),
    }
}

impl Sender {
    /// Sends a frame and waits (up to five seconds) for its access unit's
    /// packets (the one marked last).
    fn frame(&mut self, f: super::super::camera::YuvFrame) -> Vec<Vec<u8>> {
        // Past the pacing gap (a little under 1/15 s).
        std::thread::sleep(Duration::from_millis(70));
        self.frames.as_ref().unwrap().send(f).unwrap();
        self.access_unit()
    }

    fn access_unit(&mut self) -> Vec<Vec<u8>> {
        let mut packets = Vec::new();
        let until = Instant::now() + Duration::from_secs(5);
        while Instant::now() < until {
            match self.out.try_recv() {
                Ok(p) => {
                    let last = p[1] & 0x80 != 0;
                    packets.push(p);
                    if last {
                        return packets;
                    }
                }
                Err(_) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        panic!("no access unit ({} packets)", packets.len());
    }

    fn finish(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        self.frames = None;
        self.thread.take().unwrap().join().unwrap();
    }
}

fn video_packet(rtp: &[u8]) -> VideoPacket {
    VideoPacket {
        payload: rtp[12..].to_vec(),
        marker: rtp[1] & 0x80 != 0,
        seq: u16::from_be_bytes([rtp[2], rtp[3]]),
        timestamp: u32::from_be_bytes([rtp[4], rtp[5], rtp[6], rtp[7]]),
    }
}

/// Decodes an access unit's RTP packets: (width, height, whether IDR).
fn decode(
    depack: &mut Depacketizer,
    dec: &mut super::super::codec::H264Decoder,
    packets: &[Vec<u8>],
) -> Option<(u32, u32, bool)> {
    for p in packets {
        if let Output::AccessUnit(au, idr) = depack.push(&video_packet(p)) {
            // The decoder takes NAL units; split the access unit at its
            // start codes.
            let mut last = None;
            for nal in split_annex_b(&au) {
                if let Some(f) = dec.decode(&nal).unwrap() {
                    last = Some((f.width, f.height, idr));
                }
            }
            return last;
        }
    }
    None
}

fn split_annex_b(au: &[u8]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut i = 0;
    let mut start = None;
    while i + 4 <= au.len() {
        if au[i..i + 4] == START {
            if let Some(s) = start {
                out.push(au[s..i].to_vec());
            }
            start = Some(i + 4);
            i += 4;
        } else {
            i += 1;
        }
    }
    if let Some(s) = start {
        out.push(au[s..].to_vec());
    }
    out
}

#[test]
fn the_sender_encodes_frames_paces_them_and_follows_the_processors_limits() {
    let mut tx = start_sender(TEST_CFG, 0xC0FE);
    let mut depack = Depacketizer::default();
    let mut dec = super::super::codec::H264Decoder::new().unwrap();

    // The first frame: a keyframe, decodable, on our SSRC and payload
    // type; the preview of what we send is published.
    let au = tx.frame(frame(0, W, H));
    assert!(au.iter().all(|p| p[1] & 0x7f == 107));
    assert!(au.iter().all(|p| p[8..12] == 0xC0FEu32.to_be_bytes()));
    assert_eq!(decode(&mut depack, &mut dec, &au), Some((W, H, true)));
    assert!(!tx.keyframe.load(Ordering::Relaxed));
    let preview = super::super::frames::latest("test-video-preview").unwrap();
    assert_eq!((preview.width, preview.height), (W, H));

    // The next one follows on: one timestamp, sequence numbers on.
    let next = tx.frame(frame(4, W, H));
    let seq = |p: &Vec<u8>| u16::from_be_bytes([p[2], p[3]]);
    assert_eq!(seq(&next[0]), seq(au.last().unwrap()).wrapping_add(1));
    let ts: Vec<&[u8]> = next.iter().map(|p| &p[4..8]).collect();
    assert!(ts.windows(2).all(|w| w[0] == w[1]));
    assert_ne!(au[0][4..8].to_vec(), next[0][4..8].to_vec());
    assert_eq!(decode(&mut depack, &mut dec, &next), Some((W, H, false)));

    // A keyframe asked for (a PLI) comes next.
    tx.keyframe.store(true, Ordering::Relaxed);
    let key = tx.frame(frame(8, W, H));
    assert_eq!(decode(&mut depack, &mut dec, &key).map(|d| d.2), Some(true));

    // A frame too short for its size is skipped: nothing goes out.
    let mut short = frame(0, W, H);
    short.data.truncate(100);
    std::thread::sleep(Duration::from_millis(70));
    tx.frames.as_ref().unwrap().send(short).unwrap();

    // Nothing new: the last picture is sent again (a still screen).
    let again = tx.access_unit();
    assert!(!again.is_empty());
    assert_eq!(
        decode(&mut depack, &mut dec, &again).map(|d| (d.0, d.1)),
        Some((W, H))
    );

    // The processor asks for at most 4 macroblocks a frame: the picture
    // shrinks to fit (a new encoder, so a keyframe).
    tx.control.set(SendLimits {
        max_fs: 4,
        max_kbps: 100,
        max_fps: 10,
    });
    // The loop takes new limits up from its next frame on: two frames,
    // decoded in turn by a decoder that starts at the small keyframe.
    std::thread::sleep(Duration::from_millis(40));
    let first = tx.frame(frame(12, W, H));
    std::thread::sleep(Duration::from_millis(40));
    let second = tx.frame(frame(13, W, H));
    let mut depack2 = Depacketizer::default();
    let mut dec2 = super::super::codec::H264Decoder::new().unwrap();
    let d1 = decode(&mut depack2, &mut dec2, &first);
    let (w, h, idr) = decode(&mut depack2, &mut dec2, &second).expect("the small picture");
    assert!(idr || d1.is_some_and(|d| d.2 && (d.0, d.1) == (w, h)));
    assert!(w.div_ceil(16) * h.div_ceil(16) <= 4, "{w}x{h}");
    // A new bitrate at the same size and rate is set in place: no
    // keyframe.
    tx.control.set(SendLimits {
        max_fs: 4,
        max_kbps: 80,
        max_fps: 10,
    });
    std::thread::sleep(Duration::from_millis(60));
    let same = tx.frame(frame(16, W, H));
    assert_eq!(
        decode(&mut depack2, &mut dec2, &same).map(|d| d.2),
        Some(false)
    );
    tx.finish();
}

#[test]
fn the_sender_ends_when_its_source_or_receiver_goes() {
    // The frames' sender dropped: the loop returns.
    let mut tx = start_sender(TEST_CFG, 1);
    tx.frames = None;
    tx.thread.take().unwrap().join().unwrap();
    // The RTP receiver dropped: the loop returns at the next frame.
    let tx = start_sender(TEST_CFG, 2);
    let Sender {
        frames,
        out,
        thread,
        ..
    } = tx;
    drop(out);
    frames.as_ref().unwrap().send(frame(0, W, H)).unwrap();
    thread.unwrap().join().unwrap();
}

#[test]
fn the_receiver_decodes_what_the_sender_sends_and_publishes_it() {
    let mut tx = start_sender(TEST_CFG, 0xBEEF);
    let rx = VideoReceiver::start("test-video-rx");
    assert_eq!(rx.key(), "test-video-rx");
    // It wants a keyframe from the start (it may join mid-stream).
    assert!(rx.keyframe_wanted.load(Ordering::Relaxed));
    let au = tx.frame(frame(0, W, H));
    for p in &au {
        rx.push(video_packet(p));
    }
    let until = Instant::now() + Duration::from_secs(5);
    while super::super::frames::latest("test-video-rx").is_none() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    let f = super::super::frames::latest("test-video-rx").expect("a decoded frame");
    assert_eq!((f.width, f.height), (W, H));
    assert_eq!(f.rgba().len(), (W * H * 4) as usize);
    // Kept as the decoder's planes (converted on the GPU when drawn).
    assert!(f.yuv().is_some_and(|y| !y.alpha));
    assert!(!rx.keyframe_wanted.load(Ordering::Relaxed));

    // A packet lost from the next frame: it asks for a keyframe again.
    let next = tx.frame(frame(4, W, H));
    let mut next: Vec<_> = next.iter().map(|p| video_packet(p)).collect();
    next.last_mut().unwrap().seq = next.last().unwrap().seq.wrapping_add(5);
    for p in next {
        rx.push(p);
    }
    let until = Instant::now() + Duration::from_secs(5);
    while !rx.keyframe_wanted.load(Ordering::Relaxed) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(rx.keyframe_wanted.load(Ordering::Relaxed));
    tx.finish();
    // Dropping the receiver takes its frames down.
    drop(rx);
    assert!(super::super::frames::latest("test-video-rx").is_none());
}

#[test]
fn a_presenters_camera_decodes_with_its_implicit_mask() {
    let mut tx = start_sender(TEST_CFG, 7);
    super::super::frames::set_implicit_mask("test-video-masked", true);
    let rx = VideoReceiver::start("test-video-masked");
    // A dark left half (background, cleared) and a bright right half.
    let mut f = frame(0, W, H);
    for y in 0..H as usize {
        for x in 0..W as usize {
            f.data[y * W as usize + x] = if x < W as usize / 2 { 5 } else { 200 };
        }
    }
    for p in &tx.frame(f) {
        rx.push(video_packet(p));
    }
    let until = Instant::now() + Duration::from_secs(5);
    while super::super::frames::latest("test-video-masked").is_none() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    let got = super::super::frames::latest("test-video-masked").expect("a decoded frame");
    // Planes with an alpha plane; RGBA on demand.
    assert!(got.yuv().is_some_and(|y| y.alpha));
    let rgba = got.rgba();
    let alpha = |x: usize, y: usize| rgba[(y * W as usize + x) * 4 + 3];
    assert_eq!(alpha(4, H as usize / 2), 0, "the background clears");
    assert_eq!(alpha(W as usize - 4, H as usize / 2), 255);
    super::super::frames::set_implicit_mask("test-video-masked", false);
    tx.finish();
}

#[test]
fn senders_say_when_they_ended_and_keyframes_are_requested_by_fir_too() {
    // A FIR (RFC 5104) naming our SSRC in its FCI.
    let mut fir = vec![0x84, 206, 0, 4];
    fir.extend_from_slice(&1u32.to_be_bytes());
    fir.extend_from_slice(&0u32.to_be_bytes());
    fir.extend_from_slice(&42u32.to_be_bytes());
    fir.extend_from_slice(&[3, 0, 0, 0]);
    assert!(wants_keyframe(&fir, 42));
    assert!(!wants_keyframe(&fir, 43));
    // A PLI naming no media source asks everyone.
    assert!(wants_keyframe(&pli(1, 0), 99));
    // A length running past the end stops the scan.
    let mut bad = pli(1, 42);
    bad[3] = 9;
    assert!(!wants_keyframe(&bad, 42));
    assert_eq!(capture_format(None), (SEND_W, SEND_H, 15));
    assert_eq!(
        capture_format(Some(super::super::camera::AVATAR_DEVICE)),
        (AVATAR_W, AVATAR_H, 30)
    );
    set_screen_motion(true);
    assert!(screen_motion());
    set_screen_motion(false);
}

/// TASK-1007: a 1:1 call's camera goes at 30 fps (at 15, Teams desktop's
/// re-offers could end the call); 0.6.2's 640x360 stays, and meetings, the
/// avatar and the preview before a call are as they were.
#[test]
fn a_one_to_one_calls_camera_goes_at_30_fps_and_a_meetings_at_15() {
    let one = |device, one_to_one| {
        let ((w, h, fps), cfg) = camera_send(device, one_to_one);
        (w, h, fps, cfg.fps, cfg.kbps)
    };
    assert_eq!(one(None, true), (640, 360, 30, 30, 800));
    assert_eq!(one(Some("pipewire:cam"), true), (640, 360, 30, 30, 800));
    assert_eq!(one(None, false), (640, 360, 15, 15, 600));
    let avatar = Some(super::super::camera::AVATAR_DEVICE);
    assert_eq!(one(avatar, true), (1280, 720, 30, 30, 1500));
    assert_eq!(one(avatar, false), (1280, 720, 30, 30, 1500));
    // The camera's picture before a call: 0.6.2's.
    assert_eq!(capture_format(None), (SEND_W, SEND_H, 15));
}

/// A camera's sender as a call starts it, without effects or a preview.
fn camera_sender(one_to_one: bool) -> Sender {
    let (_, cfg) = camera_send(None, one_to_one);
    start_sender(
        SendConfig {
            preview: None,
            effects: false,
            ..cfg
        },
        0xF111,
    )
}

/// Pictures the sender has sent so far (access units, one marked packet
/// each).
fn sent_so_far(tx: &mut Sender) -> usize {
    let mut units = 0;
    while let Ok(p) = tx.out.try_recv() {
        if p[1] & 0x80 != 0 {
            units += 1;
        }
    }
    units
}

/// Gives the sender `fps` new pictures a second for `secs`, on a schedule
/// (no drift), and returns how many it was given and how many it sent.
fn feed_at(tx: &mut Sender, fps: f64, secs: f64) -> (usize, usize) {
    let start = Instant::now();
    let n = (fps * secs).round() as usize;
    for i in 0..n {
        let at = start + Duration::from_secs_f64(i as f64 / fps);
        std::thread::sleep(at.saturating_duration_since(Instant::now()));
        tx.frames
            .as_ref()
            .unwrap()
            .send(frame(i as u8, W, H))
            .unwrap();
    }
    let end = start + Duration::from_secs_f64(secs);
    std::thread::sleep(end.saturating_duration_since(Instant::now()));
    (n, sent_so_far(tx))
}

/// TASK-1007: a 1:1 call's camera that gives 15 or 16.5 fps (a laptop's in
/// dim light, though its mode says 30) is still sent at about 30: the gaps
/// are filled with the last picture again (live, 2026-12-23: Teams
/// desktop's re-offers ended a call sent at 15 fps and settled at 25 and 30).
#[test]
fn a_one_to_one_camera_giving_15_or_16_5_fps_is_sent_at_about_30() {
    for fps in [15.0, 16.5] {
        let mut tx = camera_sender(true);
        let (given, sent) = feed_at(&mut tx, fps, 3.0);
        tx.finish();
        let rate = sent as f64 / 3.0;
        assert!(
            (26.0..=36.0).contains(&rate),
            "{fps} fps in: {sent} pictures sent for {given} given, {rate:.1} a second"
        );
    }
}

/// A 1:1 camera that gives 30 fps is sent as it comes, nothing filled in
/// (a frame a little late isn't a gap).
#[test]
fn a_one_to_one_camera_giving_30_fps_is_sent_as_it_comes() {
    let mut tx = camera_sender(true);
    let (given, sent) = feed_at(&mut tx, 30.0, 3.0);
    tx.finish();
    assert!(
        sent + 3 >= given && sent <= given + given / 10,
        "{sent} pictures sent for {given} given"
    );
}

/// A 1:1 camera that stops: its last picture is sent again for a second at
/// most, then nothing, so a stopped camera doesn't look alive.
#[test]
fn a_stopped_one_to_one_camera_is_sent_again_for_a_second_at_most() {
    let mut tx = camera_sender(true);
    feed_at(&mut tx, 15.0, 1.0);
    std::thread::sleep(Duration::from_millis(1500));
    let after = sent_so_far(&mut tx);
    std::thread::sleep(Duration::from_millis(1000));
    let later = sent_so_far(&mut tx);
    tx.finish();
    assert!(
        (10..=31).contains(&after),
        "{after} pictures sent again after the camera stopped"
    );
    assert_eq!(
        later, 0,
        "still sending more than a second after it stopped"
    );
}

/// A meeting's camera is as it was: what the camera gives, nothing filled
/// in, at 10 fps as at 15 (the meeting's media processor asks for its own).
#[test]
fn a_meetings_camera_is_sent_as_it_comes() {
    for fps in [10.0, 15.0] {
        let mut tx = camera_sender(false);
        let (given, sent) = feed_at(&mut tx, fps, 2.0);
        tx.finish();
        assert!(
            sent <= given && sent + 2 >= given,
            "{fps} fps in: {sent} pictures sent for {given} given"
        );
    }
}
