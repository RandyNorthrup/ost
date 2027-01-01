// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The video sender's loop fed synthetic frames (no camera), its RTP
//! decoded back through the receiver's thread, and the receiver's
//! keyframe and implicit-mask paths; and scaling a camera frame.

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
    estimated_kbps: 300,
    preview: Some("test-video-preview"),
    repeat: Some(Duration::from_millis(300)),
    health: super::super::call_health::Kind::VideoSend,
    effects: false,
    avatar: false,
    fill: false,
};

/// The sender's loop on its own thread, as the camera's sender runs it.
struct Sender {
    frames: Option<mpsc::SyncSender<super::super::camera::YuvFrame>>,
    out: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    stop: Arc<AtomicBool>,
    keyframe: Arc<AtomicBool>,
    control: Arc<SendControl>,
    line: Arc<RtpLine>,
    thread: Option<std::thread::JoinHandle<()>>,
}

fn start_sender(cfg: SendConfig, ssrc: u32) -> Sender {
    start_sender_with(cfg, ssrc, Arc::new(SendControl::default()))
}

/// `start_sender` with the call's own controls (a 1:1 call's or a
/// meeting's).
fn start_sender_with(cfg: SendConfig, ssrc: u32, control: Arc<SendControl>) -> Sender {
    let (ftx, frx) = mpsc::sync_channel(4);
    let (otx, out) = tokio::sync::mpsc::unbounded_channel();
    let stop = Arc::new(AtomicBool::new(false));
    let keyframe = Arc::new(AtomicBool::new(true));
    let line = RtpLine::new(ssrc);
    let thread = {
        let (stop, keyframe, control) = (stop.clone(), keyframe.clone(), control.clone());
        let line = line.clone();
        std::thread::spawn(move || {
            send_loop(
                frx,
                RtpOut {
                    tx: otx,
                    pt: 107,
                    line,
                    bwe: None,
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
        line,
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
        ssrc: 0,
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
        max_mbps: 0,
        fps_cap: 0,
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
    assert_eq!(tx.line.target_bps(), 100_000);
    // A new bitrate at the same size and rate is set in place: no
    // keyframe (again from the second frame on).
    tx.control.set(SendLimits {
        max_fs: 4,
        max_kbps: 80,
        max_fps: 10,
        max_mbps: 0,
        fps_cap: 0,
    });
    for n in [16, 17] {
        std::thread::sleep(Duration::from_millis(60));
        let same = tx.frame(frame(n, W, H));
        assert_eq!(
            decode(&mut depack2, &mut dec2, &same).map(|d| d.2),
            Some(false)
        );
    }
    assert_eq!(tx.line.target_bps(), 80_000);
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

    // A packet lost from the next frame: once the frames after it are
    // past the reorder wait, it asks for a keyframe again.
    for t in 4..14 {
        for p in tx.frame(frame(t, W, H)).iter().map(|p| video_packet(p)) {
            let mut p = p;
            p.seq = p.seq.wrapping_add(5);
            rx.push(p);
        }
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
    assert_eq!(capture_format(None), (SEND_W, SEND_H, 30));
    assert_eq!(
        capture_format(Some(super::super::camera::AVATAR_DEVICE)),
        (AVATAR_W, AVATAR_H, 30)
    );
    set_screen_motion(true);
    assert!(screen_motion());
    set_screen_motion(false);
}

// Scaling a camera frame (scale_plane, halve_plane, scale_i420).

/// A plane of `w`x`h` with a pattern that isn't flat (a slanted ramp).
fn ramp(w: usize, h: usize) -> Vec<u8> {
    (0..w * h)
        .map(|i| ((i % w) * 7 + (i / w) * 3) as u8)
        .collect()
}

#[test]
fn a_plane_kept_at_its_size_is_unchanged() {
    let src = ramp(40, 24);
    let mut out = Vec::new();
    scale_plane(&src, 40, 24, 40, 24, &mut out);
    assert_eq!(out, src);
}

#[test]
fn a_flat_plane_stays_flat_at_any_size() {
    for (w, h, nw, nh) in [
        (64, 48, 20, 14),
        (64, 48, 31, 9),
        (16, 8, 50, 30),
        (8, 8, 1, 1),
    ] {
        let mut out = Vec::new();
        scale_plane(&vec![77u8; w * h], w, h, nw, nh, &mut out);
        assert_eq!(out.len(), nw * nh);
        assert!(out.iter().all(|&v| v == 77), "{w}x{h} -> {nw}x{nh}");
    }
}

#[test]
fn halving_is_the_mean_of_each_two_by_two_block() {
    // 4x2 -> 2x1: the 2x2 means (rounded), no bilinear on top.
    let src = [0u8, 2, 10, 20, 4, 6, 30, 41];
    let mut out = Vec::new();
    scale_plane(&src, 4, 2, 2, 1, &mut out);
    assert_eq!(out, [3, 25]);
}

#[test]
fn a_ramp_keeps_its_ends_and_order_when_scaled() {
    // A row from 0 to 255 shrunk and stretched: its order and ends stay.
    let row: Vec<u8> = (0..=255).map(|v| v as u8).collect();
    for nw in [7usize, 100, 300] {
        let mut out = Vec::new();
        scale_plane(&row, 256, 1, nw, 1, &mut out);
        assert!(out.windows(2).all(|p| p[0] <= p[1]), "{nw}: {out:?}");
        assert!(out[0] < 20 && out[nw - 1] > 235, "{nw}: {out:?}");
    }
}

#[test]
fn an_i420_frame_scales_each_plane_on_its_own() {
    let (w, h, nw, nh) = (32usize, 16usize, 12usize, 6usize);
    let mut frame = vec![50u8; w * h];
    frame.extend(vec![100u8; w * h / 4]);
    frame.extend(vec![200u8; w * h / 4]);
    let out = scale_i420(&frame, w as u32, h as u32, nw as u32, nh as u32);
    assert_eq!(out.len(), nw * nh * 3 / 2);
    let (y, c) = out.split_at(nw * nh);
    let (u, v) = c.split_at(nw * nh / 4);
    assert!(y.iter().all(|&p| p == 50));
    assert!(u.iter().all(|&p| p == 100));
    assert!(v.iter().all(|&p| p == 200));
}

/// The mean of the area each output pixel covers, in floating point.
fn area_means(src: &[u8], (w, h): (usize, usize), (nw, nh): (usize, usize)) -> Vec<u8> {
    // A side's source pixels under output pixel `i`, each with its share.
    let shares = |i: usize, len: usize, n: usize| {
        let (from, to) = (
            i as f64 * len as f64 / n as f64,
            (i + 1) as f64 * len as f64 / n as f64,
        );
        (from as usize..(to.ceil() as usize).min(len))
            .map(|k| {
                (
                    k,
                    (to.min(k as f64 + 1.0) - from.max(k as f64)) / (to - from),
                )
            })
            .collect::<Vec<_>>()
    };
    let cols: Vec<_> = (0..nw).map(|x| shares(x, w, nw)).collect();
    let mut out = Vec::with_capacity(nw * nh);
    for y in 0..nh {
        let rows = shares(y, h, nh);
        for col in &cols {
            let mut sum = 0.0;
            for &(r, wy) in &rows {
                for &(c, wx) in col {
                    sum += src[r * w + c] as f64 * wy * wx;
                }
            }
            out.push(sum.round() as u8);
        }
    }
    out
}

/// A shrink of 2 to 4 times doesn't alias (TASK-0895): on the finest detail
/// there is, no pixel is more than a level off its area's mean. At 1920x1080
/// to 640x360, halving first and then bilinear sampling were up to 15
/// (checkerboard), 43 (lines) and 36 (noise) off, bilinear sampling alone 113,
/// 170 and 114.
#[test]
fn a_shrink_of_two_to_four_times_is_the_mean_of_each_area() {
    type Pixel = fn(usize, usize) -> u8;
    for (w, h, nw, nh) in [
        (1920, 1080, 640, 360),
        (1280, 720, 400, 226),
        (2560, 1440, 960, 540),
        // Both ends of the range, and odd sizes.
        (200, 201, 100, 100),
        (400, 400, 100, 100),
        (301, 171, 101, 57),
        (7, 5, 3, 2),
        (3, 3, 1, 1),
    ] {
        let pictures: [(&str, Pixel); 4] = [
            (
                "checkerboard",
                |x, y| if (x + y) % 2 == 0 { 0 } else { 255 },
            ),
            ("columns", |x, _| if x % 2 == 0 { 0 } else { 255 }),
            ("rows", |_, y| if y % 2 == 0 { 0 } else { 255 }),
            ("noise", |x, y| {
                ((y * 2560 + x).wrapping_mul(2654435761) >> 13) as u8
            }),
        ];
        for (name, pixel) in pictures {
            let src: Vec<u8> = (0..w * h).map(|i| pixel(i % w, i / w)).collect();
            let mut out = Vec::new();
            scale_plane(&src, w, h, nw, nh, &mut out);
            let want = area_means(&src, (w, h), (nw, nh));
            assert_eq!(out.len(), want.len());
            let worst = out.iter().zip(&want).map(|(a, b)| a.abs_diff(*b)).max();
            assert!(worst <= Some(1), "{w}x{h} -> {nw}x{nh} {name}: {worst:?}");
        }
    }
}

/// Its weights always sum to one, up to the last column and row: white stays
/// white at every width and height in the range.
#[test]
fn a_shrink_of_two_to_four_times_keeps_white_white() {
    for n in 1..=64usize {
        for len in 2 * n..=4 * n {
            for (w, h, nw, nh) in [(len, 3, n, 1), (3, len, 1, n)] {
                let mut out = Vec::new();
                scale_plane(&vec![255u8; w * h], w, h, nw, nh, &mut out);
                assert_eq!(out, vec![255u8; nw * nh], "{w}x{h} -> {nw}x{nh}");
            }
        }
    }
}

#[test]
fn one_to_one_camera_keeps_the_fixed_rate_while_the_estimate_is_at_its_start() {
    let mut cap = EstimateCap::new(true);
    // The estimate stuck at its 608 kbit/s start: (608 - 64) * 0.85 is
    // about 462 kbit/s, below the fixed 600.
    for _ in 0..3 {
        assert_eq!(cap.apply(SEND_KBPS, 608_000), SEND_KBPS);
    }
    // No estimate at all: the fixed rate too.
    assert_eq!(cap.apply(SEND_KBPS, 0), SEND_KBPS);
}

#[test]
fn one_to_one_camera_follows_the_estimate_once_it_has_been_above_the_floor() {
    let mut cap = EstimateCap::new(true);
    assert_eq!(cap.apply(SEND_KBPS, 608_000), SEND_KBPS);
    // 1 Mbit/s: (1000 - 64) * 0.85 = 795 kbit/s, above 600; the camera's
    // own target still bounds it.
    assert_eq!(cap.apply(SEND_KBPS, 1_000_000), SEND_KBPS);
    // Back down: now it follows, below the fixed rate.
    assert_eq!(cap.apply(SEND_KBPS, 608_000), 462);
    assert_eq!(cap.apply(SEND_KBPS, 300_000), 200);
    // The cap never goes under 50 kbit/s.
    assert_eq!(cap.apply(SEND_KBPS, 70_000), 50);
    // A higher target (a share) is bounded by the estimate once above.
    assert_eq!(cap.apply(1500, 1_000_000), 795);
}

#[test]
fn one_to_one_screen_share_keeps_its_rate_while_the_estimate_is_stuck() {
    let mut cap = EstimateCap::new(true);
    // A share (1500 kbit/s) is application-limited and never lifts the estimate off its start.
    for _ in 0..3 {
        assert_eq!(cap.apply(1500, 608_000), 1500);
    }
    // Above its own rate (about 1.8 Mbit/s): it follows the estimate.
    assert_eq!(cap.apply(1500, 2_000_000), 1500);
    assert_eq!(cap.apply(1500, 1_000_000), 795);
}

#[test]
fn meeting_camera_follows_the_estimate_from_the_start() {
    let mut cap = EstimateCap::new(false);
    assert_eq!(cap.apply(SEND_KBPS, 608_000), 462);
    assert_eq!(cap.apply(SEND_KBPS, 0), SEND_KBPS);
}

/// A 1:1 call that reads REMB (Teams desktop's), fed one REMB a second
/// from `rembs` (bit/s), with 40 kbit/s of audio throughout. From tick
/// `on` (100 ms each) a sender whose own rate is `own` sends what its cap
/// leaves, up to what its pictures take at that tick (`takes`, kbit/s).
/// Its cap at every tick from `on`.
fn remb_caps_of(rembs: &[u64], on: usize, own: u32, takes: impl Fn(usize) -> u32) -> Vec<u32> {
    use super::super::rtp;
    let mut s = super::super::send_bwe::SendSide::with(None, Some(1), true);
    let mut cap = EstimateCap::new(true);
    let t0 = Instant::now();
    let mut seq = 0u16;
    let mut send = |s: &mut super::super::send_bwe::SendSide, bytes: usize, at| {
        let mut p = rtp::encode(96, seq, 0, 1, &vec![0; bytes - 12]);
        seq = seq.wrapping_add(1);
        s.stamp(&mut p, at);
    };
    let mut caps = Vec::new();
    for tick in 0..rembs.len() * 10 {
        let at = t0 + Duration::from_millis(tick as u64 * 100);
        if tick % 10 == 0 {
            let remb = super::super::remb::build(5, rembs[tick / 10], &[9]);
            s.on_rtcp(&remb, at).expect("an estimate");
        }
        // 100-byte audio packets every 20 ms.
        for _ in 0..5 {
            send(&mut s, 100, at);
        }
        if tick < on {
            continue;
        }
        let (bps, _) = s.estimate(at).expect("the REMB");
        let kbps = cap.apply_remb(own, bps, s.remb_holds(at));
        caps.push(kbps);
        // 100 ms at that rate, in packets of up to 1000 bytes.
        let bytes = kbps.min(takes(tick)) as usize * 125 / 10;
        let n = bytes.div_ceil(1000);
        for _ in 0..n {
            send(&mut s, bytes / n, at);
        }
    }
    caps
}

/// `remb_caps_of` for the camera on from the first REMB, sending its cap.
fn remb_caps(rembs: &[u64]) -> Vec<u32> {
    remb_caps_of(rembs, 0, SEND_KBPS, |_| u32::MAX)
}

/// An uplink too slow for the camera's own rate, in a 1:1 call whose
/// peer sends REMB: a REMB that stays low, steady or not, bounds the
/// camera within 4 s of the first (3 s of sending against it). A REMB of 0 is the estimate's floor,
/// not "no estimate".
#[test]
fn a_one_to_one_camera_follows_a_remb_that_stays_low() {
    // Around 500 kbit/s as Teams desktop's REMB read behind a 500 kbit/s
    // uplink cap (240 to 640).
    let noisy = [
        640_000, 310_000, 520_000, 240_000, 600_000, 380_000, 450_000, 300_000,
    ];
    for (rembs, last) in [
        ([300_000; 8], video_kbps_of(300_000)),
        (noisy, video_kbps_of(300_000)),
        ([0; 8], 50),
    ] {
        let caps = remb_caps(&rembs);
        assert!(
            caps[..30].iter().all(|&k| k == SEND_KBPS),
            "{rembs:?}: {caps:?}"
        );
        assert!(caps[40] < SEND_KBPS, "{rembs:?}: {caps:?}");
        assert_eq!(caps.last(), Some(&last), "{rembs:?}");
    }
}

/// A REMB is no measurement of a link we didn't push against. A 1:1 call
/// with the camera off for 30 s: 40 kbit/s of audio hold a libwebrtc-style
/// peer's REMB at about 70 kbit/s (1.5 times what arrives and 10). The
/// camera then starts at its own rate, and only 3 s of sending against a
/// REMB still that low make it one.
#[test]
fn a_remb_held_low_by_audio_alone_doesnt_cap_the_camera_coming_on() {
    let caps = remb_caps_of(&[70_000; 40], 300, SEND_KBPS, |_| u32::MAX);
    assert!(caps[..30].iter().all(|&k| k == SEND_KBPS), "{caps:?}");
    assert!(caps[40] < SEND_KBPS, "{caps:?}");
}

/// A still shared screen sending 50 kbit/s, with audio, holds the peer's
/// REMB at 1.5 times that and 10 (145 kbit/s): the share keeps its own
/// rate however long it stays. Once it moves and sends more than the
/// REMB, 3 s of that make the REMB its cap.
#[test]
fn a_still_share_isnt_held_to_the_remb_it_sends_under() {
    let caps = remb_caps_of(&[145_000; 20], 0, 1500, |tick| {
        if tick < 100 { 50 } else { u32::MAX }
    });
    assert!(caps[..130].iter().all(|&k| k == 1500), "{caps:?}");
    assert!(caps[140] < 1500, "{caps:?}");
}

/// A peer's receive-side estimator ramping up from its start (8 % a
/// second, from what it got) is no measurement of the link: the camera
/// isn't held to it, which would keep it too low for the REMB to rise,
/// and goes by it once it has risen above the camera's own rate.
#[test]
fn a_one_to_one_camera_isnt_held_to_a_remb_still_ramping_up() {
    let rembs: Vec<u64> = (0..14)
        .map(|i| (400_000.0 * 1.08f64.powi(i)) as u64)
        .collect();
    assert!(video_kbps_of(rembs[8]) < SEND_KBPS, "low for over 3 s");
    let caps = remb_caps(&rembs);
    assert!(caps.iter().all(|&k| k == SEND_KBPS), "{caps:?}");
    // Above it now: followed from here on, down as well.
    let mut s = super::super::send_bwe::SendSide::with(None, Some(1), true);
    let mut cap = EstimateCap::new(true);
    let t0 = Instant::now();
    for (i, r) in rembs.iter().enumerate() {
        let at = t0 + Duration::from_secs(i as u64);
        s.on_rtcp(&super::super::remb::build(5, *r, &[9]), at);
        let (bps, _) = s.estimate(at).unwrap();
        cap.apply_remb(SEND_KBPS, bps, s.remb_holds(at));
    }
    assert_eq!(
        cap.apply_remb(SEND_KBPS, 400_000, false),
        video_kbps_of(400_000)
    );
}

/// MS-H264PF's frame rate table (7.5, 12.5, 15, 25, 30, 50, 60): each
/// rate goes to the index of the nearest entry.
#[test]
fn frame_rates_take_their_ms_h264pf_table_index() {
    for (fps, index) in [
        (0, 0),
        (7, 0),
        (9, 0),
        (10, 1),
        (13, 1),
        (14, 2),
        (15, 2),
        (20, 2),
        (21, 3),
        (25, 3),
        (27, 3),
        (28, 4),
        (30, 4),
        (40, 4),
        (41, 5),
        (50, 5),
        (55, 5),
        (56, 6),
        (60, 6),
        (120, 6),
    ] {
        assert_eq!(fps_index(fps), index, "{fps} fps");
    }
}

/// Every H.264 level's limits are Table A-1's (macroblocks a second and a
/// frame, MaxBR in kbit/s), level 1b's too; the frame no larger than we
/// send, and a peer's max-fps (15 here) holding the rate.
#[test]
fn each_level_gives_table_a1s_limits() {
    let largest = (SEND_W / 16) * (SEND_H / 16);
    for (profile, mbps, fs, br) in [
        ("42e00a", 1485, 99, 64),
        ("42f00b", 1485, 99, 128),
        ("42e00b", 3000, 396, 192),
        ("42e00c", 6000, 396, 384),
        ("42e00d", 11880, 396, 768),
        ("42e014", 11880, 396, 2000),
        ("42e015", 19800, 792, 4000),
        ("42e016", 20250, 1620, 4000),
        ("42e01e", 40500, 1620, 10000),
        ("42e01f", 108000, 3600, 14000),
        ("42e020", 216000, 5120, 20000),
        ("42e028", 245760, 8192, 20000),
        ("42e029", 245760, 8192, 50000),
        ("42e02a", 522240, 8704, 50000),
        ("42e032", 589824, 22080, 135000),
        ("42e033", 983040, 36864, 240000),
        ("42e034", 2073600, 36864, 240000),
    ] {
        let l = negotiated_limits(profile, "max-fps=1500").expect(profile);
        assert_eq!(l.max_mbps, mbps, "{profile}");
        assert_eq!(l.max_fs, fs.min(largest), "{profile}");
        assert_eq!(l.max_kbps, br, "{profile}");
        assert_eq!(l.fps_cap, 15, "{profile}");
        assert_eq!(
            l.max_fps,
            (mbps / fs.min(largest)).clamp(1, 15),
            "{profile}"
        );
    }
}

/// A received stream's line goes to the log at most every 5 s, with the
/// pictures a second since the last one.
#[test]
fn a_received_streams_stats_are_logged_every_five_seconds() {
    let mut s = ReceiveStats {
        pictures: 60,
        ..ReceiveStats::default()
    };
    let r = ReorderCounts::default();
    // The first call starts the clock.
    s.maybe_log("video", &r);
    assert_eq!(s.pictures_logged, 0);
    let back = Instant::now()
        .checked_sub(ReceiveStats::EVERY + Duration::from_millis(10))
        .unwrap();
    s.last = Some(back);
    s.maybe_log("video", &r);
    assert_eq!(s.pictures_logged, 60);
    assert!(s.last.is_some_and(|t| t > back));
}

/// The camera loop's steps read the clock themselves: one light frame, or
/// one rate a step takes, changes no step at once.
#[test]
fn a_single_note_at_the_clock_changes_no_step() {
    let mut o = Overuse::new();
    assert_eq!(
        o.note(
            Duration::from_millis(1),
            Duration::from_millis(33),
            (1280, 720)
        ),
        None
    );
    let mut s = BitrateScaler::new();
    assert_eq!(s.note(5000, 30), None);
    assert_eq!(s.level(), 0);
}

/// The camera goes at a fixed size and rate only where the test variable
/// (OST_TEST_VIDEO_SEND) asks for one a test build reads.
#[test]
fn the_camera_is_fixed_only_by_the_test_variable() {
    let asked = crate::dev_env_string("OST_TEST_VIDEO_SEND").and_then(|v| parse_forced_send(&v));
    assert_eq!(forced_send(), asked);
}

/// What the GPU decoder's answer counts as for the fall-back: pictures
/// shown; none, after a picture (waiting its turn) or before one (no
/// keyframe yet); a damaged stream; one the GPU path doesn't do; and the
/// GPU's own failure.
#[cfg(all(feature = "video", target_os = "linux"))]
#[test]
fn the_gpu_decoders_answers_count_as_their_outcomes() {
    use super::super::vaapi_h264_dec::{Error, Picture};
    let picture = Picture {
        width: 2,
        height: 2,
        y: vec![0; 4],
        u: vec![0; 1],
        v: vec![0; 1],
    };
    assert_eq!(gpu_outcome(&Ok(vec![picture]), false), GpuOutcome::Shown);
    assert_eq!(gpu_outcome(&Ok(Vec::new()), true), GpuOutcome::Quiet);
    assert_eq!(gpu_outcome(&Ok(Vec::new()), false), GpuOutcome::Waiting);
    assert_eq!(
        gpu_outcome(&Err(Error::Broken("gap")), true),
        GpuOutcome::Damaged
    );
    assert_eq!(
        gpu_outcome(&Err(Error::Unsupported("4:4:4")), true),
        GpuOutcome::Refused
    );
    assert_eq!(
        gpu_outcome(&Err(Error::Gpu("vaEndPicture")), true),
        GpuOutcome::Failed
    );
}

// TASK-1007: a 1:1 call's camera goes at 30 fps, its gaps filled. The
// figures come from a walk of the sender's own rules (fill_due,
// fill_fresh, the Pacer) over set camera times, so no load can change
// them; the threads check only what load can't turn.

/// The pictures a filling 1:1 camera sender sends at a limit of `fps`,
/// given the camera's picture times (from the start), up to `until`: when
/// (from the start) and whether each is a picture again. As `send_loop`:
/// a camera picture that has come goes before a picture again, and only
/// camera pictures go through the Pacer.
fn walk(camera: &[Duration], fps: u32, until: Duration) -> Vec<(Duration, bool)> {
    let t0 = Instant::now();
    let frame = frame_of(fps);
    let mut pacer = Pacer::default();
    let (mut camera_at, mut last_sent, mut have_last) = (None, t0, false);
    let mut next = camera.iter().map(|d| t0 + *d).peekable();
    let mut sent = Vec::new();
    loop {
        let fill_at = camera_at
            .filter(|_| have_last)
            .and_then(|c| fill_due(c, last_sent, frame));
        // The camera's picture when it comes no later than the repeat.
        let camera_next = next
            .peek()
            .copied()
            .filter(|c| fill_at.is_none_or(|f| *c <= f));
        if let Some(c) = camera_next {
            next.next();
            if c > t0 + until {
                break;
            }
            camera_at = Some(c);
            if pacer.admit(c, fps) {
                (last_sent, have_last) = (c, true);
                sent.push((c - t0, false));
            }
        } else if let Some(f) = fill_at {
            if f > t0 + until {
                break;
            }
            if camera_at.is_some_and(|c| fill_fresh(c, f, frame)) {
                last_sent = f;
                sent.push((f - t0, true));
            } else {
                have_last = false;
            }
        } else {
            break;
        }
    }
    sent
}

/// A camera that gives 15 fps for 2 s, then 16.5 for 2 s, then 30 a
/// little early or late (up to 3 ms) for 2 s, then 10 for 2 s, then
/// stops; walked at a limit of 30 fps for 10 s.
fn walked() -> (Vec<Duration>, Vec<(Duration, bool)>) {
    let us = Duration::from_micros;
    let mut camera: Vec<Duration> = (0..30u64).map(|k| us(k * 1_000_000 / 15)).collect();
    camera.extend((0..33u64).map(|k| us(2_000_000 + k * 2_000_000 / 33)));
    let jitter = [0i64, 3000, -3000, 2000];
    camera
        .extend((0..60u64).map(|k| {
            us((4_000_000 + (k * 1_000_000 / 30) as i64 + jitter[k as usize % 4]) as u64)
        }));
    camera.extend((0..20u64).map(|k| us(6_000_000 + k * 100_000)));
    let sent = walk(&camera, 30, Duration::from_secs(10));
    (camera, sent)
}

/// The camera's pictures and the pictures again sent from `from` to `to`
/// seconds.
fn sent_between(sent: &[(Duration, bool)], from: u64, to: u64) -> (usize, usize) {
    let (from, to) = (Duration::from_secs(from), Duration::from_secs(to));
    let within: Vec<_> = sent
        .iter()
        .filter(|(t, _)| (from..to).contains(t))
        .collect();
    let again = within.iter().filter(|(_, a)| *a).count();
    (within.len() - again, again)
}

/// A call's camera sender as a call starts it (`meeting` or 1:1), without
/// effects or a preview.
fn camera_sender(meeting: bool) -> Sender {
    let cfg = SendConfig {
        preview: None,
        effects: false,
        ..CAMERA
    };
    start_sender_with(cfg, 0xF111, SendControl::for_call(meeting))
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
/// (no drift): how many it was given, how many it sent, and how long the
/// feeding took.
fn feed_at(tx: &mut Sender, fps: f64, secs: f64) -> (usize, usize, Duration) {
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
    (n, sent_so_far(tx), start.elapsed())
}

/// A 1:1 call's camera is captured and sent at 30 fps, where Teams
/// desktop's re-offers settle (live 2026-12-23: calls sent at 15 fps ended
/// after 99 re-offers; at 30 they went on); a meeting's at what its media
/// processor asks for, here 15: never more than that, however late the
/// pictures come.
#[test]
fn a_one_to_one_calls_camera_goes_at_30_fps_and_a_meetings_at_15() {
    assert_eq!(capture_format(None), (SEND_W, SEND_H, 30));
    assert_eq!(CAMERA.fps, 30);
    const { assert!(CAMERA.fill && !AVATAR.fill) };
    let mut meeting = camera_sender(true);
    meeting.control.set(SendLimits {
        max_fs: 3600,
        max_kbps: 600,
        max_fps: 15,
        max_mbps: 0,
        fps_cap: 0,
    });
    let (given, sent, took) = feed_at(&mut meeting, 30.0, 2.0);
    meeting.finish();
    let most = (took.as_secs_f64() * 15.0).ceil() as usize + 2;
    assert!(
        sent <= most,
        "meeting: {sent} pictures sent for {given} given in {took:?}"
    );
}

/// A 1:1 call's camera that gives 15 or 16.5 fps (a laptop's in dim light,
/// though its mode says 30), or 10, is still sent at about 30: each gap is
/// filled with the last picture again, every camera picture going too.
/// (16.5 a second is 33 sent: a picture again 50 ms after one, the next
/// from the camera 10.6 ms later.) A real sender given 15 a second sends
/// more than it was given.
#[test]
fn a_one_to_one_camera_giving_15_or_16_5_fps_is_sent_at_about_30() {
    let (_, sent) = walked();
    assert_eq!(sent_between(&sent, 0, 2), (30, 30), "15 fps");
    assert_eq!(sent_between(&sent, 2, 4), (33, 33), "16.5 fps");
    assert_eq!(sent_between(&sent, 6, 8), (20, 40), "10 fps");
    let mut tx = camera_sender(false);
    let (given, sent, _) = feed_at(&mut tx, 15.0, 1.0);
    tx.finish();
    assert!(sent > given, "{sent} pictures sent for {given} given");
}

/// A 1:1 camera that gives 30 fps, a little early or late, is sent as it
/// comes, nothing filled in.
#[test]
fn a_one_to_one_camera_giving_30_fps_is_sent_as_it_comes() {
    let (_, sent) = walked();
    assert_eq!(sent_between(&sent, 4, 6), (60, 0));
}

/// A 1:1 camera that stops: its last picture is sent again for a second at
/// most, then nothing, so a stopped camera doesn't look alive; a sender
/// that wakes late sends no old picture.
#[test]
fn a_stopped_one_to_one_camera_is_sent_again_for_a_second_at_most() {
    let (camera, sent) = walked();
    let stopped = *camera.last().unwrap();
    let after: Vec<_> = sent.iter().filter(|(t, _)| *t > stopped).collect();
    assert_eq!(after.len(), 29);
    assert!(
        after
            .iter()
            .all(|(t, again)| *again && *t <= stopped + FILL_FOR)
    );
    let t = Instant::now();
    let frame = frame_of(30);
    assert!(fill_fresh(t, t + FILL_FOR + frame, frame));
    assert!(!fill_fresh(t, t + FILL_FOR + frame * 2, frame));
    // A real sender: nothing more once well past a second.
    let mut tx = camera_sender(false);
    feed_at(&mut tx, 15.0, 0.5);
    std::thread::sleep(Duration::from_millis(2500));
    sent_so_far(&mut tx);
    std::thread::sleep(Duration::from_millis(1000));
    let later = sent_so_far(&mut tx);
    tx.finish();
    assert_eq!(later, 0, "still sending long after the camera stopped");
}

/// A due fill that finds its sender woke late (busy, or the machine slept)
/// sends no old picture, and drops it, so no more are due; in time it
/// sends the last picture. Without a camera picture yet, nothing goes.
#[test]
fn a_sender_that_wakes_late_sends_no_old_picture() {
    let t = Instant::now();
    let frame = frame_of(30);
    let mut last = Some(7u8);
    assert_eq!(
        fill_take(&mut last, Some(t), t + FILL_FOR + frame, frame),
        Some(7)
    );
    assert_eq!(last, None);
    let mut last = Some(7u8);
    assert_eq!(
        fill_take(&mut last, Some(t), t + FILL_FOR + frame * 2, frame),
        None
    );
    assert_eq!(last, None);
    let mut last = Some(7u8);
    assert_eq!(fill_take(&mut last, None, t, frame), None);
    // And the send loop's due fill goes through it.
    let src = include_str!("webrtc_video.rs");
    let send_loop = &src[src.find("fn send_loop(").unwrap()..];
    assert_eq!(send_loop.matches("match fill_take(").count(), 1);
}

/// A meeting's camera is sent as it comes, nothing filled in: never more
/// pictures than it was given, at 10 fps as at 15.
#[test]
fn a_meetings_camera_is_sent_as_it_comes() {
    for fps in [10.0, 15.0] {
        let mut tx = camera_sender(true);
        let (given, sent, _) = feed_at(&mut tx, fps, 1.0);
        tx.finish();
        assert!(
            sent <= given,
            "{fps} fps in: {sent} pictures sent for {given} given"
        );
    }
}

/// A camera picture too busy for its rate even at the encoder's coarsest
/// (snow, 640x360 at 150 kbit/s and 15 fps: about twice that) is sent a size
/// smaller after a few seconds, though the bitrate alone suits 640x360.
#[cfg(target_os = "linux")]
#[test]
fn a_busy_camera_picture_goes_out_a_size_smaller() {
    // (A camera's sender answers whoever asks for a still: not beside the
    // tests that ask for one.)
    let _guard = still_test_lock();
    let cfg = SendConfig {
        fps: 15,
        kbps: 150,
        estimated_kbps: 150,
        preview: None,
        ..CAMERA
    };
    let mut tx = start_sender_with(cfg, 0xF112, SendControl::for_call(true));
    let mut depack = Depacketizer::default();
    let mut dec = super::super::codec::H264Decoder::new().unwrap();
    let mut seed = 0x1194_u64;
    let (mut unit, mut sizes) = (Vec::new(), Vec::new());
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) && sizes.len() < 2 {
        let data = super::super::codec::h264_tests::snow_of(640, 360, &mut seed);
        tx.frames
            .as_ref()
            .unwrap()
            .send(super::super::camera::YuvFrame {
                width: 640,
                height: 360,
                data,
            })
            .unwrap();
        std::thread::sleep(Duration::from_millis(66));
        while let Ok(p) = tx.out.try_recv() {
            let last = p[1] & 0x80 != 0;
            unit.push(p);
            if last
                && let Some((w, h, _)) = decode(&mut depack, &mut dec, &std::mem::take(&mut unit))
                && sizes.last() != Some(&(w, h))
            {
                sizes.push((w, h));
            }
        }
    }
    tx.finish();
    assert_eq!(sizes, [(640, 360), (480, 270)]);
}

/// When a filling sender sends its last picture again: one and a half
/// frames after the camera's, then a frame apart, never past FILL_FOR.
#[test]
fn a_gap_is_filled_from_one_and_a_half_frames_to_a_second() {
    let t = Instant::now();
    let frame = frame_of(30);
    assert_eq!(fill_due(t, t, frame), Some(t + frame * 3 / 2));
    let sent = t + frame * 3 / 2;
    assert_eq!(fill_due(t, sent, frame), Some(sent + frame));
    assert_eq!(fill_due(t, t + FILL_FOR, frame), None);
    assert_eq!(fill_due(t, t + FILL_FOR - frame, frame), Some(t + FILL_FOR));
}

/// The size a picture is sent at, by one rule for camera pictures and
/// pictures sent again: as it is under the caps it was sent under, smaller
/// once a cap is lowered (the peer's max-fs, efficiency mode, the sender's
/// own step), and a forced size whatever came.
#[test]
fn a_picture_is_sent_at_the_size_the_caps_allow_now() {
    // 640x360 is 40x23 = 920 macroblocks.
    assert_eq!(sent_size((640, 360), 0, false, None, None), (640, 360));
    assert_eq!(sent_size((640, 360), 920, false, None, None), (640, 360));
    assert_eq!(sent_size((640, 360), 920, false, Some(0), None), (640, 360));
    let lowered = sent_size((640, 360), 300, false, None, None);
    assert!(lowered.0 < 640 && lowered.1 < 360, "{lowered:?}");
    assert_eq!(lowered, fit_to_fs(640, 360, 300));
    assert_eq!(
        sent_size((1280, 720), 0, true, None, None),
        fit_to_fs(1280, 720, EFFICIENT_FS)
    );
    assert_eq!(
        sent_size((640, 360), 0, false, Some(300), None),
        fit_to_fs(640, 360, 300)
    );
    assert_eq!(
        sent_size((640, 360), 0, false, None, Some((320, 180, 15))),
        (320, 180)
    );
}

/// A 1:1 camera at 15 fps whose max-fs is lowered in a gap (a re-offer
/// asking for a smaller size, the frame rate and bitrate as they were):
/// its last picture isn't sent again in the old size. Counted over the
/// whole fill window with nothing fed, so load can't change it: at most
/// the one picture already being encoded when the cap came (without the
/// check, about 30 go). Then the camera's next pictures go.
#[test]
fn a_lowered_max_fs_stops_the_fill_in_the_old_size() {
    let mut tx = camera_sender(false);
    feed_at(&mut tx, 15.0, 0.5);
    // W x H is 4 x 3 = 12 macroblocks; 4 holds it to about half.
    tx.control.set(SendLimits {
        max_fs: 4,
        max_kbps: 4000,
        max_fps: 30,
        max_mbps: 0,
        fps_cap: 0,
    });
    std::thread::sleep(FILL_FOR + Duration::from_millis(500));
    let in_gap = sent_so_far(&mut tx);
    let (_, after, _) = feed_at(&mut tx, 15.0, 0.4);
    tx.finish();
    assert!(in_gap <= 1, "{in_gap} pictures sent again in the old size");
    assert!(after > 0, "the camera's next pictures went");
}

/// A camera that goes (a device pulled: its capture ends) ends a filling
/// sender at once, with no `stop`: nothing is sent again after it.
#[test]
fn a_filling_sender_ends_when_its_camera_goes() {
    let mut tx = camera_sender(false);
    feed_at(&mut tx, 15.0, 0.3);
    tx.frames = None;
    tx.thread.take().unwrap().join().unwrap();
    sent_so_far(&mut tx);
    assert!(tx.out.try_recv().is_err());
    assert!(!tx.stop.load(Ordering::Relaxed));
}

/// The RTP sequence number of `p`.
fn seq_of(p: &[u8]) -> u16 {
    u16::from_be_bytes([p[2], p[3]])
}

/// TASK-1220: while the call is held its pictures are dropped before they
/// are encoded or numbered, however many come: the first packet after the
/// hold is numbered right after the last one before it (a long hold would
/// otherwise skip more numbers than SRTP's rollover guess bridges, and our
/// video wouldn't come back), and it starts a keyframe. Through SRTP, a
/// receiver that saw the packets before the hold opens it.
#[test]
fn a_held_calls_pictures_use_up_no_sequence_numbers() {
    let held = Arc::new(AtomicBool::new(false));
    let mut tx = start_sender_with(
        TEST_CFG,
        0x5EED,
        SendControl::for_call_held(false, held.clone()),
    );
    let mut before = tx.frame(frame(0, W, H));
    before.extend(tx.frame(frame(1, W, H)));
    let last = seq_of(before.last().unwrap());

    held.store(true, Ordering::Relaxed);
    // Several thousand pictures, a millisecond apart: over three seconds,
    // past many of the pacer's slots (each would have been encoded).
    for n in 0..3000u32 {
        tx.frames
            .as_ref()
            .unwrap()
            .send(frame(n as u8, W, H))
            .unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    // Its repeat of a still picture is dropped too.
    std::thread::sleep(Duration::from_millis(400));
    let mut during = Vec::new();
    while let Ok(p) = tx.out.try_recv() {
        during.push(seq_of(&p));
    }
    assert!(
        during.is_empty(),
        "sent while held: {} packets",
        during.len()
    );

    held.store(false, Ordering::Relaxed);
    let after = tx.frame(frame(9, W, H));
    assert_eq!(
        seq_of(&after[0]).wrapping_sub(last),
        1,
        "numbers used up while held"
    );
    let mut depack = Depacketizer::default();
    let mut dec = super::super::codec::H264Decoder::new().unwrap();
    assert_eq!(
        decode(&mut depack, &mut dec, &after).map(|d| d.2),
        Some(true),
        "a keyframe first"
    );

    let (ours, theirs) = (srtp_material(41), srtp_material(42));
    let mut send = super::super::srtp::SrtpStreams::new(&ours, &theirs).unwrap();
    let mut recv = super::super::srtp::SrtpStreams::new(&theirs, &ours).unwrap();
    for p in before.iter().chain(&after) {
        let sealed = send.protect(p).unwrap();
        assert_eq!(&recv.unprotect(&sealed).unwrap(), p, "packet {}", seq_of(p));
    }
    tx.finish();
}

/// TASK-1220: a held 1:1 camera's gaps aren't filled. The camera keeps
/// giving pictures at 15 fps while the call is held; none of them, and
/// none of the fill's repeats of the last one, goes out: the hold's gate
/// comes before the fill's own send as before the camera's.
#[test]
fn a_held_one_to_one_camera_sends_no_fill() {
    let held = Arc::new(AtomicBool::new(false));
    let cfg = SendConfig {
        preview: None,
        effects: false,
        ..CAMERA
    };
    let mut tx = start_sender_with(cfg, 0xF112, SendControl::for_call_held(false, held.clone()));
    feed_at(&mut tx, 15.0, 0.5);
    std::thread::sleep(Duration::from_millis(100));
    sent_so_far(&mut tx);
    // Held just after a camera picture went (it goes first: on a busy
    // machine its encoding takes a while), then a camera gap of three
    // frames, where its fill is due after one and a half.
    tx.frame(frame(1, W, H));
    let until = Instant::now() + Duration::from_secs(2);
    let mut went = 0;
    while went == 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(2));
        went = sent_so_far(&mut tx);
    }
    assert!(went > 0, "the picture before the hold");
    held.store(true, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(100));
    let (given, sent, _) = feed_at(&mut tx, 15.0, 1.0);
    assert_eq!(sent, 0, "{sent} pictures sent while held ({given} given)");
    tx.finish();
}

/// TASK-1220: nothing from before a hold goes out after it. A camera held
/// in a gap and resumed: no picture leaves until the camera gives a new one
/// (that one a keyframe), neither the repeat of a still picture nor a 1:1
/// camera's fill sending the last one from before the hold. The repeat
/// keeps its picture through any hold, so that part holds whatever the
/// timing; the fill's shows only in a hold shorter than its gap.
#[test]
fn nothing_from_before_a_hold_goes_out_after_it() {
    let one_to_one = SendConfig {
        preview: None,
        effects: false,
        ..CAMERA
    };
    // Each hold long enough for the loop to take the picture given in it,
    // and short enough to end before the repeat (300 ms after the last
    // picture) or the fill (half a frame past the next one) is due.
    for (what, hold, cfg) in [("repeat", 100, TEST_CFG), ("fill", 25, one_to_one)] {
        let held = Arc::new(AtomicBool::new(false));
        let mut tx =
            start_sender_with(cfg, 0x0DD5, SendControl::for_call_held(false, held.clone()));
        tx.frame(frame(1, W, H));
        // Held, a picture dropped there, and resumed, inside the gap.
        held.store(true, Ordering::Relaxed);
        tx.frames.as_ref().unwrap().send(frame(2, W, H)).unwrap();
        std::thread::sleep(Duration::from_millis(hold));
        held.store(false, Ordering::Relaxed);
        // Past the repeat's 300 ms and the fill's gaps.
        std::thread::sleep(Duration::from_millis(700));
        assert_eq!(
            sent_so_far(&mut tx),
            0,
            "{what}: a picture from before the hold went out after it"
        );
        let after = tx.frame(frame(3, W, H));
        let mut depack = Depacketizer::default();
        let mut dec = super::super::codec::H264Decoder::new().unwrap();
        assert_eq!(
            decode(&mut depack, &mut dec, &after).map(|d| d.2),
            Some(true),
            "{what}: the new picture is a keyframe"
        );
        tx.finish();
    }
}

/// SRTP keys from `seed`.
fn srtp_material(seed: u8) -> super::super::srtp::SrtpKeyingMaterial {
    super::super::srtp::SrtpKeyingMaterial {
        master_key: std::array::from_fn(|i| seed.wrapping_add(i as u8)),
        master_salt: std::array::from_fn(|i| seed.wrapping_mul(7).wrapping_add(i as u8)),
        tag: 1,
    }
}
