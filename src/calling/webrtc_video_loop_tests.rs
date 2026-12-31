// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Behaviour tests for `webrtc_video`'s send, decode and preview loops
//! (`send_loop_with`, `decode_loop_with`, `preview_loop`, `CameraPreview`,
//! `show_picture`) driven synchronously over synthetic frames, packets,
//! flags and a stepped clock (no camera, no wall-clock sleeps).

use super::*;
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const W: u32 = 64;
const H: u32 = 48;

/// Synthetic I420 frame: diagonal luma ramp shifted by `n`, neutral chroma.
fn ramp_frame(n: u8, w: u32, h: u32) -> super::super::camera::YuvFrame {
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

/// Synthetic cut-out I420 frame: black background (`Y = 0`), person (`Y = 150`)
/// in `x = 20..44, y = 8..48`, neutral chroma.
fn cutout_frame(w: u32, h: u32) -> super::super::camera::YuvFrame {
    let (wu, hu) = (w as usize, h as usize);
    let mut data = vec![0u8; wu * hu * 3 / 2];
    for y in 8..hu {
        data[y * wu + 20..y * wu + 44].fill(150);
    }
    data[wu * hu..].fill(128);
    super::super::camera::YuvFrame {
        width: w,
        height: h,
        data,
    }
}

fn default_flags() -> SendFlags {
    SendFlags {
        efficiency: false,
        screen_motion: false,
        native_camera: false,
        presenter_mask: false,
        crop_sei: false,
        forced_send: None,
    }
}

type RecvStep = Box<
    dyn FnMut(
        &mut ScriptedSendEnv,
        Duration,
    ) -> Result<super::super::camera::YuvFrame, mpsc::RecvTimeoutError>,
>;

type NowHook = Box<dyn FnMut(&mut ScriptedSendEnv)>;

struct ScriptedSendEnv {
    now: Instant,
    flags: SendFlags,
    steps: VecDeque<RecvStep>,
    queued: VecDeque<super::super::camera::YuvFrame>,
    on_now: Option<NowHook>,
    now_calls_since_recv: usize,
}

impl ScriptedSendEnv {
    fn new(now: Instant, flags: SendFlags) -> Self {
        Self {
            now,
            flags,
            steps: VecDeque::new(),
            queued: VecDeque::new(),
            on_now: None,
            now_calls_since_recv: 0,
        }
    }

    fn push_step(
        &mut self,
        f: impl FnMut(
            &mut ScriptedSendEnv,
            Duration,
        ) -> Result<super::super::camera::YuvFrame, mpsc::RecvTimeoutError>
        + 'static,
    ) {
        self.steps.push_back(Box::new(f));
    }
}

impl SendEnv for ScriptedSendEnv {
    fn now(&mut self) -> Instant {
        self.now_calls_since_recv += 1;
        if let Some(mut hook) = self.on_now.take() {
            hook(self);
            self.on_now = Some(hook);
        }
        self.now
    }

    fn recv(
        &mut self,
        _rx: &mpsc::Receiver<super::super::camera::YuvFrame>,
        wait: Duration,
    ) -> Result<super::super::camera::YuvFrame, mpsc::RecvTimeoutError> {
        self.now_calls_since_recv = 0;
        match self.steps.pop_front() {
            Some(mut step) => step(self, wait),
            None => Err(mpsc::RecvTimeoutError::Disconnected),
        }
    }

    fn try_recv(
        &mut self,
        _rx: &mpsc::Receiver<super::super::camera::YuvFrame>,
    ) -> Result<super::super::camera::YuvFrame, mpsc::TryRecvError> {
        self.queued.pop_front().ok_or(mpsc::TryRecvError::Empty)
    }

    fn flags(&self) -> SendFlags {
        self.flags
    }
}

fn rtp_to_video_packet(rtp: &[u8]) -> VideoPacket {
    VideoPacket {
        payload: rtp[12..].to_vec(),
        marker: rtp[1] & 0x80 != 0,
        seq: u16::from_be_bytes([rtp[2], rtp[3]]),
        timestamp: u32::from_be_bytes([rtp[4], rtp[5], rtp[6], rtp[7]]),
        ssrc: u32::from_be_bytes([rtp[8], rtp[9], rtp[10], rtp[11]]),
    }
}

/// Drain every RTP packet currently in `rx`, grouped into access units by
/// the RTP marker bit.
fn drain_access_units(rx: &mut tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>) -> Vec<Vec<Vec<u8>>> {
    let mut units = Vec::new();
    let mut cur = Vec::new();
    while let Ok(pkt) = rx.try_recv() {
        let last = pkt[1] & 0x80 != 0;
        cur.push(pkt);
        if last {
            units.push(std::mem::take(&mut cur));
        }
    }
    assert!(
        cur.is_empty(),
        "unfinished access unit ({} pkts)",
        cur.len()
    );
    units
}

/// Decode a sequence of RTP access units: `(width, height, is_idr)` for each.
fn decode_units(units: &[Vec<Vec<u8>>]) -> Vec<(u32, u32, bool)> {
    let mut depack = Depacketizer::default();
    let mut dec = super::super::codec::H264Decoder::new().unwrap();
    let mut out = Vec::new();
    for unit in units {
        let mut decoded = None;
        for pkt in unit {
            if let Output::AccessUnit(au, idr) = depack.push(&rtp_to_video_packet(pkt)) {
                for nal in annexb_nals(&au) {
                    if let Some(f) = dec.decode(nal).unwrap() {
                        decoded = Some((f.width, f.height, idr));
                    }
                }
            }
        }
        out.push(decoded.expect("access unit did not decode to a picture"));
    }
    out
}

fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn run_send_loop_with(
    cfg: SendConfig,
    ssrc: u32,
    control: Option<Arc<SendControl>>,
    bwe: Option<super::super::send_bwe::Shared>,
    stop: &AtomicBool,
    keyframe: &AtomicBool,
    env: &mut ScriptedSendEnv,
) -> (Arc<RtpLine>, Vec<Vec<Vec<u8>>>) {
    let (_ftx, frx) = mpsc::sync_channel(1);
    let (otx, mut orx) = tokio::sync::mpsc::unbounded_channel();
    let line = RtpLine::new(ssrc);
    send_loop_with(
        frx,
        RtpOut {
            tx: otx,
            pt: 107,
            line: line.clone(),
            bwe,
        },
        stop,
        keyframe,
        cfg,
        control,
        env,
    );
    (line, drain_access_units(&mut orx))
}

/// `show_picture` refuses planes too short for their dimensions (publishing
/// nothing and counting nothing), clears the implicit-mask background across
/// consecutive presenter frames, and publishes a shared screen's too.
#[test]
fn show_picture_refuses_short_planes_and_publishes_masked_and_share_frames() {
    let short_key = "t-loop-show-short";
    super::super::frames::clear(short_key);
    let short_health = super::super::call_health::Stream::default();
    let mut decoded = 0u64;
    show_picture(
        short_key,
        &short_health,
        &mut decoded,
        (4, 2),
        (&[200u8; 4], &[128u8; 2], &[128u8; 2]),
        (4, 2, 2),
    );
    assert!(super::super::frames::latest(short_key).is_none());
    assert_eq!(decoded, 0);
    assert_eq!(short_health.frames.load(Ordering::Relaxed), 0);

    // Masked presenter camera: two consecutive pictures publish with alpha
    // clearing the black left half and keeping the bright right half.
    let masked_key = "t-loop-show-masked";
    super::super::frames::clear(masked_key);
    super::super::frames::set_implicit_mask(masked_key, true);
    let (mw, mh) = (W as usize, H as usize);
    let mut y = vec![0u8; mw * mh];
    for row in y.chunks_mut(mw) {
        row[mw / 2..].fill(200);
    }
    let uv = vec![128u8; mw * mh / 4];
    let masked_health = super::super::call_health::Stream::default();
    let mut masked_decoded = 0u64;
    show_picture(
        masked_key,
        &masked_health,
        &mut masked_decoded,
        (mw, mh),
        (&y, &uv, &uv),
        (mw, mw / 2, mw / 2),
    );
    let first = super::super::frames::latest(masked_key).expect("first masked picture");
    assert_eq!(masked_decoded, 1);
    assert_eq!(first.seq, 1);
    let rgba = first.rgba();
    let alpha = |x: usize, row: usize| rgba[(row * mw + x) * 4 + 3];
    assert_eq!(alpha(4, mh / 2), 0, "dark background clears");
    assert_eq!(alpha(mw - 4, mh / 2), 255, "person stays opaque");

    // Second picture: `decoded` advances 1 -> 2 (past the first-frame and
    // cadence-150 boundaries).
    show_picture(
        masked_key,
        &masked_health,
        &mut masked_decoded,
        (mw, mh),
        (&y, &uv, &uv),
        (mw, mw / 2, mw / 2),
    );
    let second = super::super::frames::latest(masked_key).expect("second masked picture");
    assert_eq!(masked_decoded, 2);
    assert_eq!(second.seq, 2);
    assert_eq!(masked_health.frames.load(Ordering::Relaxed), 2);
    super::super::frames::set_implicit_mask(masked_key, false);
    super::super::frames::clear(masked_key);

    // A shared screen's picture.
    let share_health = super::super::call_health::Stream::default();
    let mut share_decoded = 0u64;
    show_picture(
        "share",
        &share_health,
        &mut share_decoded,
        (4, 2),
        (&[120u8; 8], &[128u8; 2], &[128u8; 2]),
        (4, 2, 2),
    );
    assert_eq!(share_decoded, 1);
    assert_eq!(share_health.frames.load(Ordering::Relaxed), 1);
    assert_eq!(share_health.width.load(Ordering::Relaxed), 4);
    assert_eq!(share_health.height.load(Ordering::Relaxed), 2);
    // (Not its frame: another test's sharing line uses the same key.)
    super::super::frames::clear("share");
}

/// `decode_loop_with` decodes an IDR and a following P-frame, ignores quiet
/// timeouts, and flushes held packets on a timeout after a sequence hole to
/// ask for a keyframe.
#[test]
fn decode_loop_decodes_idr_and_p_frame_and_asks_for_a_keyframe_after_a_hole() {
    let key = "t-loop-decode";
    super::super::frames::clear(key);

    let mut enc =
        super::super::codec::H264Encoder::new_realtime(W, H, 15.0, 300, 30, u32::MAX).unwrap();
    let nals1 = enc.encode(&ramp_frame(1, W, H).data).unwrap();
    let nals2 = enc.encode(&ramp_frame(20, W, H).data).unwrap();
    assert!(
        nals1.iter().any(|n| n[0] & 0x1f == 5),
        "first frame must be an IDR"
    );
    assert!(
        !nals2.iter().any(|n| n[0] & 0x1f == 5),
        "second frame must be a P-frame"
    );

    let mut seq = 1u16;
    let mut mk = |nals: &[Vec<u8>], ts: u32| -> Vec<VideoPacket> {
        packetize(nals, MTU)
            .into_iter()
            .map(|(payload, marker)| {
                let p = VideoPacket {
                    payload,
                    marker,
                    seq,
                    timestamp: ts,
                    ssrc: 42,
                };
                seq = seq.wrapping_add(1);
                p
            })
            .collect()
    };
    let pkts1 = mk(&nals1, 9_000);
    let pkts2 = mk(&nals2, 18_000);
    // Sequence hole: skip `seq`, send `seq + 1` so Reorder holds it until Timeout.
    let gap_pkt = VideoPacket {
        payload: vec![0x41, 0x98],
        marker: true,
        seq: seq.wrapping_add(1),
        timestamp: 27_000,
        ssrc: 42,
    };
    enum Event {
        Pkt(VideoPacket),
        Timeout,
        Check(&'static str),
        End,
    }
    let mut events = VecDeque::new();
    for p in pkts1 {
        events.push_back(Event::Pkt(p));
    }
    events.push_back(Event::Check("after_idr"));
    for p in pkts2 {
        events.push_back(Event::Pkt(p));
    }
    events.push_back(Event::Check("after_p"));
    // Quiet timeout with nothing held in reorder.
    events.push_back(Event::Timeout);
    events.push_back(Event::Check("after_quiet_timeout"));
    // Out-of-order packet creating a hole, then timeout to flush it as Lost.
    events.push_back(Event::Pkt(gap_pkt));
    events.push_back(Event::Timeout);
    events.push_back(Event::Check("after_hole_timeout"));
    events.push_back(Event::End);

    let want = Arc::new(AtomicBool::new(true));
    let mut snapshots: Vec<(&'static str, bool, Option<u64>)> = Vec::new();
    decode_loop_with(
        &mut |_wait| loop {
            match events.pop_front() {
                Some(Event::Pkt(p)) => return Ok(p),
                Some(Event::Timeout) => return Err(mpsc::RecvTimeoutError::Timeout),
                Some(Event::Check(label)) => {
                    snapshots.push((
                        label,
                        want.load(Ordering::Relaxed),
                        super::super::frames::latest(key).map(|f| f.seq),
                    ));
                }
                Some(Event::End) | None => return Err(mpsc::RecvTimeoutError::Disconnected),
            }
        },
        want.clone(),
        key,
    );

    assert_eq!(
        snapshots[0],
        ("after_idr", false, Some(1)),
        "IDR publishes frame 1 and clears keyframe request"
    );
    assert_eq!(
        snapshots[1],
        ("after_p", false, Some(2)),
        "P-frame advances published picture without requesting keyframe"
    );
    assert_eq!(
        snapshots[2],
        ("after_quiet_timeout", false, Some(2)),
        "quiet timeout with empty reorder buffer leaves state unchanged"
    );
    assert_eq!(
        snapshots[3],
        ("after_hole_timeout", true, Some(2)),
        "timeout after sequence hole reports loss and asks for a keyframe"
    );
    super::super::frames::clear(key);
}

/// The pictures of a stream, each its NAL units.
fn pictures(stream: &[u8]) -> Vec<Vec<Vec<u8>>> {
    let slice = |n: &[u8]| matches!(n[0] & 0x1f, 1 | 5);
    let mut out = vec![Vec::<Vec<u8>>::new()];
    for nal in annexb_nals(stream) {
        // After a slice, anything but the same picture's next one (whose
        // first_mb_in_slice isn't 0) starts a new picture.
        let starts = !slice(nal) || nal[1] & 0x80 != 0;
        if starts && out.last().is_some_and(|p| p.iter().any(|n| slice(n))) {
            out.push(Vec::new());
        }
        out.last_mut().unwrap().push(nal.to_vec());
    }
    out
}

/// After a loss an I picture that isn't an IDR picture ends the wait too (a
/// sender may answer a keyframe request with one): it is shown, and no
/// further keyframe is asked for; a P picture before it is neither shown
/// nor the end of the wait. (`i_pictures.h264`: an IDR picture, then I
/// pictures that aren't IDR at pictures 10 and 20.)
#[test]
fn decode_loop_goes_on_from_an_i_picture_that_is_not_idr_after_a_loss() {
    let key = "t-loop-decode-i";
    super::super::frames::clear(key);
    let stream = pictures(include_bytes!("testdata/i_pictures.h264"));
    assert_eq!(stream.len(), 30);
    let idr = |p: &[Vec<u8>]| p.iter().any(|n| n[0] & 0x1f == 5);
    assert!(idr(&stream[0]) && !idr(&stream[10]));
    assert!(stream[10].iter().any(|n| starts_i_picture(n)));

    let mut seq = 0u16;
    let mut packets = |nals: &[Vec<u8>], picture: u32, missing: u16| -> VecDeque<VideoPacket> {
        seq = seq.wrapping_add(missing);
        packetize(nals, MTU)
            .into_iter()
            .map(|(payload, marker)| {
                seq = seq.wrapping_add(1);
                VideoPacket {
                    payload,
                    marker,
                    seq,
                    timestamp: 3_000 * picture,
                    ssrc: 43,
                }
            })
            .collect()
    };
    let mut to_come = VecDeque::new();
    for (n, p) in (1..).zip(&stream[..10]) {
        to_come.push_back(packets(p, n, 0));
    }
    // A P slice with a packet missing before it, then the I picture.
    to_come.push_back(packets(&[vec![0x41, 0x98]], 11, 1));
    to_come.push_back(packets(&stream[10], 12, 0));

    let want = Arc::new(AtomicBool::new(true));
    // At the start and after each picture: whether a keyframe is wanted,
    // and how many pictures were shown.
    let mut seen = Vec::new();
    let mut picture: VecDeque<VideoPacket> = VecDeque::new();
    let mut quiet = false;
    decode_loop_with(
        &mut |_wait| {
            if let Some(p) = picture.pop_front() {
                quiet = true;
                return Ok(p);
            }
            // A quiet moment: what is held behind a hole goes on.
            if std::mem::take(&mut quiet) {
                return Err(mpsc::RecvTimeoutError::Timeout);
            }
            seen.push((
                want.load(Ordering::Relaxed),
                super::super::frames::latest(key).map_or(0, |f| f.seq),
            ));
            picture = to_come.pop_front().unwrap_or_default();
            quiet = true;
            picture
                .pop_front()
                .ok_or(mpsc::RecvTimeoutError::Disconnected)
        },
        want.clone(),
        key,
    );
    let mut expected = vec![(true, 0)];
    expected.extend((1..=10).map(|n| (false, n)));
    expected.extend([(true, 10), (false, 11)]);
    assert_eq!(seen, expected);
    super::super::frames::clear(key);
}

/// When the receive queue is full, `VideoReceiver::push` drops the packet
/// and asks for a keyframe; `software_decoder` refuses corrupt parameter
/// sets without failing so a following valid IDR still decodes.
#[test]
fn video_receiver_push_sets_keyframe_when_full_and_software_decoder_survives_bad_params() {
    let (tx, _rx) = mpsc::sync_channel(1);
    let rx_handle = VideoReceiver {
        tx,
        keyframe_wanted: Arc::new(AtomicBool::new(false)),
        key: "t-loop-rx-full".to_string(),
    };
    let pkt = |seq| VideoPacket {
        payload: vec![0x41, 1],
        marker: true,
        seq,
        timestamp: 90,
        ssrc: 1,
    };
    rx_handle.push(pkt(1));
    assert!(!rx_handle.keyframe_wanted.load(Ordering::Relaxed));
    rx_handle.push(pkt(2));
    assert!(
        rx_handle.keyframe_wanted.load(Ordering::Relaxed),
        "dropping a packet on a full queue must request a keyframe"
    );

    // Malformed SPS/PPS bytes are ignored by `software_decoder`, and the
    // returned OpenH264 decoder still decodes a valid IDR picture.
    let mut bad = ParamSets::default();
    bad.note(&[
        0, 0, 0, 1, 0x67, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x01, 0x68, 0xff, 0xff,
    ]);
    assert!(!bad.annexb().is_empty());
    let mut dec = software_decoder(&bad).expect("decoder still opens");
    let mut enc =
        super::super::codec::H264Encoder::new_realtime(W, H, 15.0, 300, 30, u32::MAX).unwrap();
    let nals = enc.encode(&ramp_frame(7, W, H).data).unwrap();
    let au: Vec<u8> = nals
        .iter()
        .flat_map(|n| START.iter().chain(n))
        .copied()
        .collect();
    let pic = dec.decode(&au).unwrap().expect("valid IDR still decodes");
    assert_eq!(
        openh264::formats::YUVSource::dimensions(&pic),
        (W as usize, H as usize)
    );
}

/// `drop_still` for an older request leaves a newer request's captured still
/// intact.
#[test]
fn dropping_an_older_still_request_keeps_a_newer_still() {
    let _guard = still_test_lock();
    let pic = [16u8; 12];
    let older = ask_still();
    drop_still(older);
    let newer = ask_still();
    offer_still(&pic, 4, 2);
    drop_still(older);
    assert!(still_held());
    let got = take_still(newer).expect("newer request keeps its still");
    assert_eq!((got.width, got.height), (4, 2));
}

/// `CameraPreview::start_plain` aborts cleanly when cancelled before
/// spawning, starts and runs for the virtual avatar camera, and stops on
/// drop without calling `ended`.
#[test]
fn camera_preview_cancels_starts_and_stops_on_drop() {
    let key_cancel = "t-loop-preview-cancel";
    super::super::frames::clear(key_cancel);
    let ended_called = Arc::new(AtomicBool::new(false));
    let ended_flag = ended_called.clone();
    let cancel = AtomicBool::new(true);
    let err = CameraPreview::start_plain(
        Some(super::super::camera::AVATAR_DEVICE),
        key_cancel,
        (W, H, 30),
        Box::new(move || ended_flag.store(true, Ordering::Relaxed)),
        &cancel,
    )
    .err()
    .expect("cancelled start must fail");
    assert!(err.to_string().contains("Cancelled"), "{err:#}");
    assert!(!ended_called.load(Ordering::Relaxed));

    let key_live = "t-loop-preview-live";
    super::super::frames::clear(key_live);
    let ended_flag = ended_called.clone();
    cancel.store(false, Ordering::Relaxed);
    let preview = CameraPreview::start_plain(
        Some(super::super::camera::AVATAR_DEVICE),
        key_live,
        (W, H, 60),
        Box::new(move || ended_flag.store(true, Ordering::Relaxed)),
        &cancel,
    )
    .expect("avatar preview starts");
    assert!(preview.running());
    drop(preview);
    assert!(
        !ended_called.load(Ordering::Relaxed),
        "dropping a preview must not fire ended"
    );
    assert!(super::super::frames::latest(key_live).is_none());
}

/// `preview_loop` hands stills to waiting requests only when `with_effects`
/// is set, publishes frames, clears on exit, and calls `ended` only when
/// the camera stops on its own (not when `stop` is raised).
#[test]
fn preview_loop_effects_plain_and_stop_behaviours() {
    let _guard = still_test_lock();

    // 1. Effects enabled: takes still, publishes preview, ignores Timeout,
    //    clears on Disconnected and runs `ended`.
    let key_fx = "t-loop-prev-fx";
    super::super::frames::clear(key_fx);
    let still_id = ask_still();
    let ended_fx = Arc::new(AtomicBool::new(false));
    let ended_fx_cb = ended_fx.clone();
    let stop = AtomicBool::new(false);
    let mut step = 0u8;
    let mut saw_frame = None;
    let mut got_still = None;
    preview_loop(
        &mut |_wait| {
            step += 1;
            match step {
                1 => Ok(ramp_frame(1, W, H)),
                2 => {
                    saw_frame = super::super::frames::latest(key_fx).map(|f| (f.width, f.height));
                    got_still = take_still(still_id).map(|f| (f.width, f.height));
                    Err(mpsc::RecvTimeoutError::Timeout)
                }
                _ => Err(mpsc::RecvTimeoutError::Disconnected),
            }
        },
        key_fx,
        true,
        false,
        &stop,
        Some(Box::new(move || ended_fx_cb.store(true, Ordering::Relaxed))),
    );
    assert_eq!(saw_frame, Some((W, H)));
    assert_eq!(got_still, Some((W, H)));
    assert!(super::super::frames::latest(key_fx).is_none());
    assert!(ended_fx.load(Ordering::Relaxed));

    // 2. Plain preview (`with_effects = false`, `ended = None`): publishes
    //    preview without taking a waiting still, clears on Disconnected.
    let key_plain = "t-loop-prev-plain";
    super::super::frames::clear(key_plain);
    let waiting = ask_still();
    let mut step = 0u8;
    let mut plain_seen = None;
    let mut still_taken = true;
    preview_loop(
        &mut |_wait| {
            step += 1;
            match step {
                1 => Ok(ramp_frame(2, W, H)),
                _ => {
                    plain_seen =
                        super::super::frames::latest(key_plain).map(|f| (f.width, f.height));
                    still_taken = take_still(waiting).is_some();
                    Err(mpsc::RecvTimeoutError::Disconnected)
                }
            }
        },
        key_plain,
        false,
        false,
        &stop,
        None,
    );
    drop_still(waiting);
    assert_eq!(plain_seen, Some((W, H)));
    assert!(!still_taken, "plain preview must not answer still requests");
    assert!(super::super::frames::latest(key_plain).is_none());

    // 3. Stopped by caller (`stop = true`): clears preview and skips `ended`.
    let key_stop = "t-loop-prev-stop";
    super::super::frames::clear(key_stop);
    let ended_stop = Arc::new(AtomicBool::new(false));
    let ended_stop_cb = ended_stop.clone();
    let stop_flag = AtomicBool::new(false);
    let mut step = 0u8;
    preview_loop(
        &mut |_wait| {
            step += 1;
            if step == 1 {
                Ok(ramp_frame(3, W, H))
            } else {
                stop_flag.store(true, Ordering::Relaxed);
                Err(mpsc::RecvTimeoutError::Timeout)
            }
        },
        key_stop,
        false,
        false,
        &stop_flag,
        Some(Box::new(move || {
            ended_stop_cb.store(true, Ordering::Relaxed)
        })),
    );
    assert!(super::super::frames::latest(key_stop).is_none());
    assert!(
        !ended_stop.load(Ordering::Relaxed),
        "stopping a preview must not fire ended"
    );
}

/// Efficiency mode shrinks a 640x360 camera picture into `EFFICIENT_FS`,
/// keeps a picture that already fits unchanged, caps bitrate and BWE demand
/// to `EFFICIENT_KBPS`, and withdraws demand on exit.
#[test]
fn efficiency_mode_shrinks_camera_caps_bitrate_and_withdraws_bwe_demand() {
    let _guard = still_test_lock();
    let preview_key = "t-loop-eff-preview";
    super::super::frames::clear(preview_key);

    let t0 = Instant::now();
    let bwe: super::super::send_bwe::Shared = Arc::new(Mutex::new(
        super::super::send_bwe::SendSide::with(None, Some(1), true),
    ));
    let bwe_obs = bwe.clone();
    let mut flags = default_flags();
    flags.efficiency = true;
    let mut env = ScriptedSendEnv::new(t0, flags);
    env.push_step(|_env, _wait| Ok(ramp_frame(1, 640, 360)));
    env.push_step(move |env, _wait| {
        assert_eq!(
            bwe_obs.lock().unwrap().other_video(999),
            vec![EFFICIENT_KBPS]
        );
        env.now += Duration::from_millis(100);
        // Already fits `EFFICIENT_FS`: passed through without rescaling.
        Ok(ramp_frame(2, W, H))
    });

    let cfg = SendConfig {
        preview: Some(preview_key),
        fill: false,
        ..CAMERA
    };
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    let (line, units) = run_send_loop_with(
        cfg,
        101,
        Some(SendControl::for_call(true)),
        Some(bwe.clone()),
        &stop,
        &keyframe,
        &mut env,
    );
    assert_eq!(units.len(), 2);
    let decoded = decode_units(&units);
    let (w1, h1, _) = decoded[0];
    assert!(
        w1.div_ceil(16) * h1.div_ceil(16) <= EFFICIENT_FS && w1 <= 432 && h1 <= 240,
        "expected <= 424x240 ({EFFICIENT_FS} MB), got {w1}x{h1}"
    );
    assert_eq!((decoded[1].0, decoded[1].1), (W, H));
    assert!(
        line.target_bps() <= u64::from(EFFICIENT_KBPS) * 1000,
        "target_bps {} exceeded efficient cap",
        line.target_bps()
    );
    assert!(
        bwe.lock().unwrap().other_video(999).is_empty(),
        "VideoWant must withdraw demand on exit"
    );
    let prev = super::super::frames::latest(preview_key).expect("preview published");
    assert_eq!((prev.width, prev.height), (W, H));
    super::super::frames::clear(preview_key);
}

/// A 1:1 camera caps its bitrate to Teams' rate for its sent size (`575`
/// kbit/s at `640x360`), and lowering `SendControl`'s bitrate updates the
/// encoder in place without forcing a new encoder or keyframe.
#[test]
fn one_to_one_camera_caps_bitrate_for_size_and_updates_in_place() {
    let _guard = still_test_lock();
    let t0 = Instant::now();
    let control = SendControl::for_call(false);
    let control_step = control.clone();
    let mut env = ScriptedSendEnv::new(t0, default_flags());
    let seen_before_drop = Arc::new(Mutex::new(None));
    let seen_cb = seen_before_drop.clone();

    let (_ftx, frx) = mpsc::sync_channel(1);
    let (otx, mut orx) = tokio::sync::mpsc::unbounded_channel();
    let line = RtpLine::new(102);
    let line_step = line.clone();

    env.push_step(|_env, _wait| Ok(ramp_frame(1, 640, 360)));
    // Update SendControl before the next loop iteration reads `limits`.
    env.push_step(move |_env, _wait| {
        *seen_cb.lock().unwrap() = Some(line_step.target_bps());
        control_step.set(SendLimits {
            max_fs: 0,
            max_kbps: 300,
            max_fps: 30,
            max_mbps: 0,
            fps_cap: 0,
        });
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(100);
        Ok(ramp_frame(10, 640, 360))
    });

    let cfg = SendConfig {
        preview: None,
        fill: true,
        ..CAMERA
    };
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    send_loop_with(
        frx,
        RtpOut {
            tx: otx,
            pt: 107,
            line: line.clone(),
            bwe: None,
        },
        &stop,
        &keyframe,
        cfg,
        Some(control),
        &mut env,
    );

    assert_eq!(
        *seen_before_drop.lock().unwrap(),
        Some(575_000),
        "1:1 640x360 camera must cap at Teams' 575 kbit/s"
    );
    assert_eq!(
        line.target_bps(),
        300_000,
        "bitrate drop must update the encoder target in place"
    );
    let units = drain_access_units(&mut orx);
    let decoded = decode_units(&units);
    assert_eq!(decoded, vec![(640, 360, true), (640, 360, false)]);
}

/// On a 1:1 camera's fill path (`again`): a lowered bitrate updates the
/// encoder in place, a pending keyframe request forces an IDR fill picture,
/// and switching to native X-H264UC suppresses fills.
#[test]
fn one_to_one_fill_updates_bitrate_honours_keyframe_and_skips_native() {
    let _guard = still_test_lock();
    let t0 = Instant::now();
    let control = SendControl::for_call(false);
    let control_step = control.clone();
    let stop = AtomicBool::new(false);
    let keyframe = Arc::new(AtomicBool::new(false));
    let kf_step = keyframe.clone();

    let (_ftx, frx) = mpsc::sync_channel(1);
    let (otx, mut orx) = tokio::sync::mpsc::unbounded_channel();
    let line = RtpLine::new(103);
    let line_step = line.clone();
    let bitrate_after_first = Arc::new(Mutex::new(0u64));
    let bitrate_after_fill = Arc::new(Mutex::new(0u64));
    let b1 = bitrate_after_first.clone();
    let b2 = bitrate_after_fill.clone();

    let mut env = ScriptedSendEnv::new(t0, default_flags());
    // Frame 1 at 64x48 (1:1 size cap = 175 kbit/s).
    env.push_step(|_env, _wait| Ok(ramp_frame(1, W, H)));
    // Lower SendControl before the fill iteration reads `limits` at top of loop.
    env.push_step(move |_env, _wait| {
        *b1.lock().unwrap() = line_step.target_bps();
        control_step.set(SendLimits {
            max_fs: 0,
            max_kbps: 100,
            max_fps: 15,
            max_mbps: 0,
            fps_cap: 0,
        });
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Fill 1 at due time with the lowered bitrate (100 kbit/s).
    env.push_step(|env, wait| {
        env.now += wait;
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Fill 2 with a keyframe request: forces an IDR fill picture.
    let line_step2 = line.clone();
    env.push_step(move |env, wait| {
        *b2.lock().unwrap() = line_step2.target_bps();
        kf_step.store(true, Ordering::Relaxed);
        env.now += wait;
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Turn on native X-H264UC before the next iteration checks `fill_at`.
    env.push_step(|env, _wait| {
        env.flags.native_camera = true;
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Under native X-H264UC, `filling && !native_camera` is false, so a
    // timeout sends no fill packet.
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(250);
        Err(mpsc::RecvTimeoutError::Timeout)
    });

    let cfg = SendConfig {
        fps: 15,
        preview: None,
        fill: true,
        ..CAMERA
    };
    send_loop_with(
        frx,
        RtpOut {
            tx: otx,
            pt: 107,
            line: line.clone(),
            bwe: None,
        },
        &stop,
        &keyframe,
        cfg,
        Some(control),
        &mut env,
    );

    assert_eq!(*bitrate_after_first.lock().unwrap(), 175_000);
    assert_eq!(*bitrate_after_fill.lock().unwrap(), 100_000);
    assert!(!keyframe.load(Ordering::Relaxed));
    let units = drain_access_units(&mut orx);
    let decoded = decode_units(&units);
    assert_eq!(
        decoded,
        vec![(W, H, true), (W, H, false), (W, H, true)],
        "initial IDR, bitrate-updated P fill, keyframe IDR fill, and nothing under native"
    );
}

/// On the fill path: raising `stop` while a fill picture is being encoded
/// drops the encoded picture instead of sending it, and closing the RTP
/// receiver exits the loop cleanly.
#[test]
fn one_to_one_fill_drops_picture_on_stop_and_exits_when_sink_closes() {
    let _guard = still_test_lock();
    let cfg = SendConfig {
        fps: 15,
        preview: None,
        fill: true,
        ..CAMERA
    };

    // 1. `stop` raised right after `enc.encode` finishes on the fill path.
    let t0 = Instant::now();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_hook = stop.clone();
    let keyframe = AtomicBool::new(false);
    let in_fill = Arc::new(AtomicBool::new(false));
    let in_fill_step = in_fill.clone();
    let in_fill_hook = in_fill.clone();
    let mut env = ScriptedSendEnv::new(t0, default_flags());
    env.push_step(|_env, _wait| Ok(ramp_frame(1, W, H)));
    env.push_step(move |env, wait| {
        in_fill_step.store(true, Ordering::Relaxed);
        env.now += wait;
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    env.on_now = Some(Box::new(move |env| {
        // On a fill timeout, `env.now()` calls are:
        // 1: fill_at check, 2: fill_take, 3: last_sent, 4: encoding start,
        // 5: encoding end (immediately before `if stop.load(...)`).
        if in_fill_hook.load(Ordering::Relaxed) && env.now_calls_since_recv == 5 {
            stop_hook.store(true, Ordering::Relaxed);
        }
    }));
    let (_line, units) = run_send_loop_with(
        cfg,
        104,
        Some(SendControl::for_call(false)),
        None,
        &stop,
        &keyframe,
        &mut env,
    );
    assert_eq!(units.len(), 1, "stopped fill must not send any RTP packets");

    // 2. RTP receiver closed before the fill sends: exits immediately.
    let (_ftx, frx) = mpsc::sync_channel(1);
    let (otx, orx) = tokio::sync::mpsc::unbounded_channel();
    let orx_slot = Arc::new(Mutex::new(Some(orx)));
    let orx_step = orx_slot.clone();
    let reached_step_3 = Arc::new(AtomicBool::new(false));
    let reached_step_3_cb = reached_step_3.clone();
    let mut env2 = ScriptedSendEnv::new(t0, default_flags());
    env2.push_step(|_env, _wait| Ok(ramp_frame(1, W, H)));
    env2.push_step(move |env, wait| {
        let mut rx = orx_step.lock().unwrap().take().unwrap();
        assert_eq!(drain_access_units(&mut rx).len(), 1);
        drop(rx);
        env.now += wait;
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    env2.push_step(move |_env, _wait| {
        reached_step_3_cb.store(true, Ordering::Relaxed);
        Err(mpsc::RecvTimeoutError::Disconnected)
    });
    let stop2 = AtomicBool::new(false);
    send_loop_with(
        frx,
        RtpOut {
            tx: otx,
            pt: 107,
            line: RtpLine::new(105),
            bwe: None,
        },
        &stop2,
        &keyframe,
        cfg,
        Some(SendControl::for_call(false)),
        &mut env2,
    );
    assert!(
        !reached_step_3.load(Ordering::Relaxed),
        "closed RTP sink during fill must exit send_loop_with"
    );
}

/// A repeating sender (shared screen) does not resend on a timeout shorter
/// than its repeat interval, and resends once the interval has elapsed.
#[test]
fn screen_repeat_waits_for_its_interval_before_resending() {
    let t0 = Instant::now();
    let cfg = SendConfig {
        fps: 10,
        kbps: 1500,
        estimated_kbps: 1500,
        preview: None,
        repeat: Some(Duration::from_secs(1)),
        health: super::super::call_health::Kind::ShareSend,
        effects: false,
        avatar: false,
        fill: false,
    };
    let mut env = ScriptedSendEnv::new(t0, default_flags());
    env.push_step(|_env, _wait| Ok(ramp_frame(1, W, H)));
    // 400 ms < 1 s: must not resend.
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(400);
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    let stop = Arc::new(AtomicBool::new(false));
    let stop_step = stop.clone();
    let reached_after_stop = Arc::new(AtomicBool::new(false));
    let reached_cb = reached_after_stop.clone();
    // 1100 ms >= 1 s: must resend the last picture.
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(700);
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Raising `stop` exits `while !stop` before the next queued frame is read.
    env.push_step(move |_env, _wait| {
        stop_step.store(true, Ordering::Relaxed);
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    env.push_step(move |env, _wait| {
        reached_cb.store(true, Ordering::Relaxed);
        env.now += Duration::from_millis(200);
        Ok(ramp_frame(2, W, H))
    });
    let keyframe = AtomicBool::new(false);
    let (_line, units) = run_send_loop_with(cfg, 106, None, None, &stop, &keyframe, &mut env);
    assert!(
        !reached_after_stop.load(Ordering::Relaxed),
        "raising stop must end send_loop_with before reading further frames"
    );
    assert_eq!(
        units.len(),
        2,
        "only initial frame and post-interval repeat"
    );
    let decoded = decode_units(&units);
    assert_eq!(decoded, vec![(W, H, true), (W, H, false)]);
}

/// Presenter cropping SEI and native X-H264UC switching on a cut-out camera
/// frame: plain H.264 carries `CROP_INFO_UUID` only when both
/// `presenter_mask` and `crop_sei` are on; switching to `native_camera`
/// forces an IDR keyframe on `PT_X_H264UC` whose PACSI holds both
/// `STREAM_LAYOUT_UUID` and `CROP_INFO_UUID`, and the next native frame is a
/// non-IDR P-frame without `STREAM_LAYOUT_UUID`.
#[test]
fn camera_presenter_crop_sei_and_native_x_h264uc_switching() {
    let _guard = still_test_lock();
    let frame = cutout_frame(W, H);
    assert!(
        person_window(&frame.data, W, H).is_some(),
        "test fixture must have a person window"
    );
    let t0 = Instant::now();
    let mut env = ScriptedSendEnv::new(t0, default_flags());
    let f1 = frame.data.clone();
    let f2 = frame.data.clone();
    let f3 = frame.data.clone();
    let f4 = frame.data.clone();
    let f5 = frame.data.clone();
    let mk = |data: Vec<u8>| super::super::camera::YuvFrame {
        width: W,
        height: H,
        data,
    };

    // Frame 1: crop_sei=true, presenter_mask=false (no presenter's cut-out
    // is sent): plain H.264 without crop info (initial IDR).
    env.flags.crop_sei = true;
    env.push_step(move |_env, _wait| Ok(mk(f1.clone())));
    // Frame 2: presenter_mask=true, native=false, crop_sei=false -> no crop SEI.
    env.push_step(move |env, _wait| {
        env.flags.crop_sei = false;
        env.flags.presenter_mask = true;
        env.now += Duration::from_millis(100);
        Ok(mk(f2.clone()))
    });
    // Frame 3: presenter_mask=true, native=false, crop_sei=true -> crop SEI NAL.
    env.push_step(move |env, _wait| {
        env.flags.crop_sei = true;
        env.now += Duration::from_millis(100);
        Ok(mk(f3.clone()))
    });
    // Frame 4: switch to native_camera=true, crop_sei=false -> forced IDR on
    // PT_X_H264UC with PACSI carrying stream layout + crop info.
    env.push_step(move |env, _wait| {
        env.flags.crop_sei = false;
        env.flags.native_camera = true;
        env.now += Duration::from_millis(100);
        Ok(mk(f4.clone()))
    });
    // Frame 5: still native_camera=true -> P-frame, PACSI has crop info only.
    env.push_step(move |env, _wait| {
        env.now += Duration::from_millis(100);
        Ok(mk(f5.clone()))
    });

    let cfg = SendConfig {
        fps: 15,
        preview: None,
        fill: false,
        ..CAMERA
    };
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    let (_line, units) = run_send_loop_with(
        cfg,
        107,
        Some(SendControl::for_call(true)),
        None,
        &stop,
        &keyframe,
        &mut env,
    );
    assert_eq!(units.len(), 5);

    let unit_pt = |u: &[Vec<u8>]| u[0][1] & 0x7f;
    let unit_has =
        |u: &[Vec<u8>], needle: &[u8]| u.iter().any(|pkt| contains_bytes(&pkt[12..], needle));

    assert_eq!(unit_pt(&units[0]), 107);
    assert!(
        !unit_has(&units[0], &CROP_INFO_UUID),
        "where the person is goes out for a presenter only"
    );
    assert_eq!(unit_pt(&units[1]), 107);
    assert!(!unit_has(&units[1], &CROP_INFO_UUID));
    assert_eq!(unit_pt(&units[2]), 107);
    assert!(
        unit_has(&units[2], &CROP_INFO_UUID),
        "crop_sei=true must insert CROP_INFO_UUID SEI"
    );

    assert_eq!(unit_pt(&units[3]), super::super::webrtc_audio::PT_X_H264UC);
    assert_eq!(units[3][0][12] & 0x1f, 30, "native AU opens with PACSI");
    assert!(contains_bytes(&units[3][0][12..], &STREAM_LAYOUT_UUID));
    assert!(contains_bytes(&units[3][0][12..], &CROP_INFO_UUID));

    assert_eq!(unit_pt(&units[4]), super::super::webrtc_audio::PT_X_H264UC);
    assert_eq!(units[4][0][12] & 0x1f, 30);
    assert!(
        !contains_bytes(&units[4][0][12..], &STREAM_LAYOUT_UUID),
        "native P-frame PACSI omits stream layout"
    );
    assert!(contains_bytes(&units[4][0][12..], &CROP_INFO_UUID));

    let decoded = decode_units(&units);
    assert_eq!(
        decoded,
        vec![
            (W, H, true),
            (W, H, false),
            (W, H, false),
            (W, H, true),
            (W, H, false),
        ]
    );
}

/// A sustained drop in the call's send-side bandwidth estimate steps
/// `BitrateScaler` down inside `send_loop_with` and actually shrinks the
/// encoded `640x360` camera picture into the next smaller macroblock budget.
#[test]
fn low_bitrate_estimate_steps_camera_size_down_through_send_loop() {
    let _guard = still_test_lock();
    let t0 = Instant::now();
    let bwe: super::super::send_bwe::Shared = Arc::new(Mutex::new(
        super::super::send_bwe::SendSide::with(None, Some(1), true),
    ));
    // Initial REMB at t0 -> settled by t0 + 6s; 450 kbit/s leaves 328 kbit/s
    // video budget so the scaler starts at level 2 (920 MB, fitting 640x360).
    bwe.lock()
        .unwrap()
        .on_rtcp(&super::super::remb::build(5, 450_000, &[108]), t0)
        .expect("REMB sets estimate");

    let t_start = t0 + Duration::from_secs(6);
    let bwe_drop = bwe.clone();
    let mut env = ScriptedSendEnv::new(t_start, default_flags());
    env.push_step(|_env, _wait| Ok(ramp_frame(1, 640, 360)));
    // Drop REMB before frame 2's loop iteration reads the estimate.
    env.push_step(move |env, _wait| {
        env.now += Duration::from_millis(50);
        // Drop REMB to 100 kbit/s (50 kbit/s video < level 2 minimum at 10-30 fps).
        bwe_drop
            .lock()
            .unwrap()
            .on_rtcp(&super::super::remb::build(5, 100_000, &[108]), env.now)
            .expect("lower REMB sets estimate");
        Err(mpsc::RecvTimeoutError::Timeout)
    });
    // Frame 2 starts `BitrateScaler`'s below-minimum timer.
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(50);
        Ok(ramp_frame(2, 640, 360))
    });
    // Past BITRATE_DOWN (2 s): scaler steps from level 2 (920 MB) to 3 (510 MB).
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(2_100);
        Ok(ramp_frame(3, 640, 360))
    });
    // Next frame is scaled into level 3's 510-macroblock budget.
    env.push_step(|env, _wait| {
        env.now += Duration::from_millis(100);
        Ok(ramp_frame(4, 640, 360))
    });

    let cfg = SendConfig {
        fps: 30,
        preview: None,
        fill: false,
        ..CAMERA
    };
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    let (_line, units) = run_send_loop_with(
        cfg,
        108,
        Some(SendControl::for_call(true)),
        Some(bwe),
        &stop,
        &keyframe,
        &mut env,
    );
    super::super::send_bwe::reset();

    let decoded = decode_units(&units);
    assert_eq!(decoded.len(), 4);
    assert_eq!((decoded[0].0, decoded[0].1), (640, 360));
    let (w4, h4, _) = decoded[3];
    assert!(
        w4 < 640 && w4.div_ceil(16) * h4.div_ceil(16) <= BITRATE_FS[3],
        "expected camera shrunk to <= {} MB, got {w4}x{h4}",
        BITRATE_FS[3]
    );
}

/// Sustained high effects+encode time steps CPU `Overuse` down inside
/// `send_loop_with`, shrinking a `1024x576` camera picture to `960x540`
/// (`OVERUSE_FS[1]`).
#[test]
fn cpu_overuse_steps_camera_size_down_through_send_loop() {
    let _guard = still_test_lock();
    let t0 = Instant::now();
    let mut env = ScriptedSendEnv::new(t0, default_flags());
    let base = ramp_frame(1, 1024, 576).data;
    for k in 0..22u64 {
        let data = base.clone();
        env.push_step(move |env, _wait| {
            env.now = t0 + Duration::from_millis(k * 500);
            Ok(super::super::camera::YuvFrame {
                width: 1024,
                height: 576,
                data: data.clone(),
            })
        });
    }
    // Simulate 190 ms in effects (call 4) + 190 ms in encode (call 6) = 380 ms
    // against a 200 ms frame interval (`Cadence::LONGEST`), staying strictly
    // inside the 500 ms arrival gap.
    env.on_now = Some(Box::new(|env| {
        if matches!(env.now_calls_since_recv, 4 | 6) {
            env.now += Duration::from_millis(190);
        }
    }));

    let cfg = SendConfig {
        fps: 5,
        preview: None,
        fill: false,
        ..CAMERA
    };
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    let (_line, units) = run_send_loop_with(
        cfg,
        109,
        Some(SendControl::for_call(true)),
        None,
        &stop,
        &keyframe,
        &mut env,
    );
    assert_eq!(units.len(), 22);
    let decoded = decode_units(&units);
    assert_eq!((decoded[0].0, decoded[0].1), (1024, 576));
    let (last_w, last_h, _) = *decoded.last().unwrap();
    assert!(
        last_w < 1024 && last_w.div_ceil(16) * last_h.div_ceil(16) <= OVERUSE_FS[1],
        "expected overuse step down to <= {} MB (960x540), got {last_w}x{last_h}",
        OVERUSE_FS[1]
    );
    assert_eq!((last_w, last_h), (960, 540));
}

/// The production `send_loop` entry point (`SystemSendEnv`) drains queued
/// frames to the newest one, encodes it with camera effects enabled, and
/// publishes its preview before exiting when the camera channel closes.
#[test]
fn send_loop_with_system_env_skips_stale_frame_and_publishes_preview() {
    let _guard = still_test_lock();
    let preview_key = "t-loop-sys-preview";
    super::super::frames::clear(preview_key);

    let (ftx, frx) = mpsc::sync_channel(2);
    ftx.send(ramp_frame(1, W, H)).unwrap();
    ftx.send(ramp_frame(99, W, H)).unwrap();
    drop(ftx);

    let (otx, mut orx) = tokio::sync::mpsc::unbounded_channel();
    let stop = AtomicBool::new(false);
    let keyframe = AtomicBool::new(false);
    let cfg = SendConfig {
        fps: 15,
        preview: Some(preview_key),
        fill: false,
        ..CAMERA
    };
    send_loop(
        frx,
        RtpOut {
            tx: otx,
            pt: 107,
            line: RtpLine::new(110),
            bwe: None,
        },
        &stop,
        &keyframe,
        cfg,
        Some(SendControl::for_call(true)),
    );

    let units = drain_access_units(&mut orx);
    assert_eq!(units.len(), 1, "stale queued frame must be skipped");
    assert_eq!(decode_units(&units), vec![(W, H, true)]);
    let prev = super::super::frames::latest(preview_key).expect("preview published");
    assert_eq!((prev.width, prev.height), (W, H));
    super::super::frames::clear(preview_key);
}
