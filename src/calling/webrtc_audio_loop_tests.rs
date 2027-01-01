// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The media loops packet by packet (TASK-0657.04): what the receive loop
//! plays, conceals, routes, counts and drops of late, lost, reordered,
//! forged and malformed packets, and what the send loops hold back or keep
//! sending when there is no peer, no key, no microphone or no room. The
//! loops are [`start_rx_set`]'s and [`start_tx_set`]'s.

use super::*;
use crate::calling::call_health::{self, Kind};
use crate::calling::recv_report::{self, Line, Via};
use crate::calling::{rtx, send_bwe, webrtc_video};

/// How long anything here may take before the test says it never came.
const IN_TIME: Duration = Duration::from_secs(10);

/// What [`capture`] read of the log.
#[derive(Clone, Default)]
struct Log(Arc<std::sync::Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Log {
    /// The lines that say `what`.
    fn lines(&self, what: &str) -> Vec<String> {
        let text = String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned();
        let said = text.lines().filter(|l| l.contains(what));
        said.map(str::to_string).collect()
    }
}

/// This thread's log from here on (its loops run on this thread too).
fn capture() -> (Log, tracing::subscriber::DefaultGuard) {
    crate::test_support::keep_log_lines();
    let log = Log::default();
    let sink = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || sink.clone())
        .finish();
    (log, tracing::subscriber::set_default(subscriber))
}

// ---- Receiving ----

/// The peer's payload type for Opus here.
#[cfg(feature = "audio")]
const OPUS: u8 = 111;
/// 20 ms at the call rate.
const FRAME: usize = crate::calling::audio_codec::FRAME;

/// A 20 ms Opus frame of a tone.
#[cfg(feature = "audio")]
fn opus_frame() -> Vec<u8> {
    let mut e = opus::Encoder::new(48_000, opus::Channels::Mono, opus::Application::Voip).unwrap();
    e.encode_vec(&tone(0), 400).unwrap()
}

impl Rx {
    /// Seals the peer's `rtp` packet and sends it.
    async fn seal(&mut self, rtp: &[u8]) {
        let sealed = self.peer_srtp.protect(rtp).unwrap();
        self.send(&sealed).await;
    }

    /// A packet of stream `ssrc`.
    async fn on(&mut self, ssrc: u32, pt: u8, seq: u16, payload: &[u8]) {
        let ts = u32::from(seq) * 960;
        self.seal(&rtp::encode(pt, seq, ts, ssrc, payload)).await;
    }

    /// Waits until the loop has read all we sent it (it answers our check
    /// after them), and returns what it played meanwhile: samples a time.
    async fn played(&self) -> Vec<usize> {
        let check = ice::build_ice_binding_request(
            &[9; 12],
            "local:them",
            self.local_pwd.as_bytes(),
            1,
            true,
            9,
        );
        self.send(&check).await;
        let mut buf = [0u8; 1500];
        tokio::time::timeout(IN_TIME, async {
            loop {
                let (n, _) = self.peer.recv_from(&mut buf).await.unwrap();
                if ice::get_transaction_id(&buf[..n]) == Some([9; 12]) {
                    return;
                }
            }
        })
        .await
        .expect("the loop answers our check");
        self.speaker.try_iter().map(|f| f.len()).collect()
    }
}

/// A short loss is concealed ahead of the packet after it, a packet that
/// comes after its place was concealed isn't played, and a long gap stays a
/// gap; the sequence number's wrap is no loss.
#[cfg(feature = "audio")]
#[tokio::test]
async fn lost_audio_is_concealed_and_late_audio_left_out() {
    let mut rx = start_rx_set(|c| c.opus_pt = Some(OPUS)).await;
    let f = opus_frame();
    let max = crate::calling::audio_codec::MAX_CONCEALED as u16;
    // (sequence number, frames played: concealed ones and its own)
    for (seq, frames) in [
        (100, 1),
        (103, 3),
        (102, 0),
        (101, 0),
        (104, 1),
        (105 + max, 1 + usize::from(max)),
        (106 + 2 * max + 1, 1),
        (30_000, 1),
        (60_000, 1),
        (65_534, 1),
        (65_535, 1),
        (0, 1),
        (2, 2),
    ] {
        rx.on(PEER_SSRC, OPUS, seq, &f).await;
        let played: usize = rx.played().await.iter().sum();
        assert_eq!(played, frames * FRAME, "packet {seq}");
    }
    let s = *rx.stats.lock().await;
    assert_eq!((s.packets_received, s.packets_undecryptable), (13, 0));
    rx.task.abort();
}

/// PCMU has no concealment: after a loss only the packet itself plays, and
/// one with no samples plays nothing.
#[tokio::test]
async fn lost_pcmu_stays_a_gap_and_an_empty_packet_is_silent() {
    let mut rx = start_rx().await;
    rx.rtp(0, 1, &[0x80; 160]).await;
    assert_eq!(rx.played().await.len(), 1);
    rx.rtp(0, 4, &[0x80; 160]).await;
    let played = rx.played().await;
    assert_eq!(played.len(), 1);
    assert!(played[0] <= FRAME, "one packet's samples: {played:?}");
    rx.rtp(0, 5, &[]).await;
    assert_eq!(rx.played().await, [0usize; 0]);
    rx.rtp(0, 6, &[0x80; 160]).await;
    assert_eq!(rx.played().await.len(), 1);
    rx.task.abort();
}

/// Each speaker's own audio (x-much2) plays, and its losses are concealed,
/// while the meeting has negotiated it; once given up, its payload type is
/// nobody's.
#[cfg(feature = "audio")]
#[tokio::test]
async fn each_speakers_own_audio_plays_while_negotiated() {
    let pt = crate::calling::much::PAYLOAD_TYPE;
    let mut much = None;
    let mut rx = start_rx_set(|c| {
        c.much_pt.store(pt, Ordering::Relaxed);
        much = Some(c.much_pt.clone());
    })
    .await;
    let f = opus_frame();
    let mut p = vec![1, crate::calling::much::KIND_OPUS];
    p.extend(7u32.to_be_bytes());
    p.extend((f.len() as u16).to_be_bytes());
    p.extend(&f);
    for (seq, frames) in [(1, 1), (2, 1), (5, 3), (4, 0)] {
        rx.on(PEER_SSRC, pt, seq, &p).await;
        let played: usize = rx.played().await.iter().sum();
        assert_eq!(played, frames * FRAME, "packet {seq}");
    }
    much.unwrap().store(0, Ordering::Relaxed);
    rx.on(PEER_SSRC, pt, 6, &p).await;
    assert_eq!(rx.played().await, [0usize; 0], "given up");
    rx.task.abort();
}

/// Packets that decrypt but aren't whole RTP (padding longer than the
/// packet) name no stream and play nothing, on any line; the loop goes on.
#[tokio::test]
async fn malformed_packets_play_nothing_and_name_no_stream() {
    let mut rx = start_rx().await;
    let types = [0, 96, PT_H264_OFFER];
    for (n, pt) in types.into_iter().enumerate() {
        let mut p = rtp::encode(pt, 10 + n as u16, 0, 0xBAD, &[255; 40]);
        p[0] |= 0x20;
        rx.seal(&p).await;
    }
    assert_eq!(rx.played().await, [0usize; 0]);
    let s = *rx.stats.lock().await;
    assert_eq!(s.packets_received, types.len() as u64, "all decrypted");
    assert_eq!(s.audio_samples_received, 0);
    assert_eq!(rx.video.ssrc.load(Ordering::Relaxed), 0);
    rx.rtp(0, 1, &[0x80; 160]).await;
    assert_eq!(rx.played().await.len(), 1, "the loop goes on");
    rx.task.abort();
}

/// Before the call has its keys nothing the peer sends counts or plays: it
/// can't be read. With them, the same stream does.
#[tokio::test]
async fn media_before_the_keys_is_only_counted_as_unreadable() {
    let mut srtp = None;
    let mut rx = start_rx_set(|c| srtp = Some(c.srtp.clone())).await;
    let srtp = srtp.unwrap();
    let keys = srtp.lock().await.take();
    rx.rtp(0, 1, &[0x80; 160]).await;
    let rr = receiver_report(PEER_SSRC, OUR_AUDIO, 64, 3, 80);
    let sealed = rx.peer_srtp.protect_rtcp(&rr).unwrap();
    rx.send(&sealed).await;
    assert_eq!(rx.played().await, [0usize; 0]);
    let s = *rx.stats.lock().await;
    assert_eq!((s.packets_received, s.packets_undecryptable), (0, 1));
    assert_eq!(s.remote_loss, None);
    *srtp.lock().await = keys;
    rx.rtp(0, 2, &[0x80; 160]).await;
    assert_eq!(rx.played().await.len(), 1);
    rx.task.abort();
}

/// RTCP that isn't the peer's (forged, so it doesn't open) moves nothing:
/// not what the peer got of our audio, no keyframe, no retransmission. Nor
/// does the peer's report on a stream that isn't our audio.
#[tokio::test]
async fn forged_rtcp_moves_nothing() {
    let mut rx = start_rx().await;
    let now = std::time::Instant::now();
    // (Enough of them: only a share of what was sent is sent again.)
    for seq in 60..100 {
        let kept = rtp::encode(PT_H264_OFFER, seq, 90_000, OUR_VIDEO, &[7; 400]);
        rx.resend.record(&kept, now);
    }
    let report = |ssrc| receiver_report(PEER_SSRC, ssrc, 64, 3, 80);
    let asks = [
        report(OUR_AUDIO),
        webrtc_video::pli(PEER_SSRC, OUR_VIDEO),
        rtx::nack(PEER_SSRC, OUR_VIDEO, &[77]),
    ];
    for ask in &asks {
        // (With an index and a tag's room, as SRTCP has.)
        rx.send(&[ask.as_slice(), &[0x80, 0, 0, 1], &[0; 10]].concat())
            .await;
    }
    let sealed = rx.peer_srtp.protect_rtcp(&report(OUR_AUDIO + 5)).unwrap();
    rx.send(&sealed).await;
    rx.played().await;
    let resent = |rx: &Rx| {
        rx.resend
            .take(std::time::Instant::now(), rtx::RESEND_GAP)
            .len()
    };
    assert_eq!(rx.stats.lock().await.remote_loss, None);
    assert!(!rx.keyframe.load(Ordering::Relaxed));
    assert_eq!(resent(&rx), 0);
    // The peer's own do.
    for ask in &asks {
        let sealed = rx.peer_srtp.protect_rtcp(ask).unwrap();
        rx.send(&sealed).await;
    }
    rx.played().await;
    assert_eq!(rx.stats.lock().await.remote_loss, Some(0.25));
    assert!(rx.keyframe.load(Ordering::Relaxed));
    assert_eq!(resent(&rx), 1);
    // Each report replaces the last.
    let worse = receiver_report(PEER_SSRC, OUR_AUDIO, 128, 9, 160);
    let sealed = rx.peer_srtp.protect_rtcp(&worse).unwrap();
    rx.send(&sealed).await;
    rx.played().await;
    let s = *rx.stats.lock().await;
    assert_eq!((s.remote_loss, s.remote_jitter), (Some(0.5), Some(0.02)));
    rx.task.abort();
}

/// Only the peer's own address counts for transport-wide feedback: a packet
/// of its stream from elsewhere plays but isn't recorded. A call without
/// that feedback plays the same.
#[tokio::test]
async fn arrivals_from_elsewhere_are_not_fed_back() {
    let id = crate::calling::twcc::EXTENSION_ID;
    let mut rx = start_rx().await;
    let p = twcc_packet(&mut rx, id, 1);
    let other = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    other.send_to(&p, rx.to).await.unwrap();
    assert_eq!(poll(&rx.speaker).await.len(), FRAME - 47);
    assert!(!recorded(&rx));
    assert_eq!(rx.twcc.1.load(Ordering::Relaxed), 0, "names no stream");
    let p = twcc_packet(&mut rx, id, 2);
    rx.send(&p).await;
    assert_eq!(rx.played().await.len(), 1);
    assert!(recorded(&rx));
    rx.task.abort();

    let mut rx = start_rx_set(|c| c.twcc = None).await;
    let p = twcc_packet(&mut rx, id, 1);
    rx.send(&p).await;
    assert_eq!(rx.played().await.len(), 1);
    assert!(!recorded(&rx));
    rx.task.abort();
}

/// At most 32 addresses may speak DTLS and 8 are named as paths, however
/// many the peer checks us from; every signed check is answered.
#[tokio::test]
async fn a_flood_of_checked_addresses_is_bounded() {
    let mut rx = start_rx().await;
    let (mut from, mut named) = (Vec::new(), Vec::new());
    let mut buf = [0u8; 1500];
    for n in 0..=MAX_ICE_PATHS as u8 {
        let s = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let pwd = rx.local_pwd.as_bytes();
        let check = ice::build_ice_binding_request(&[n; 12], "local:them", pwd, 1, true, 9);
        s.send_to(&check, rx.to).await.unwrap();
        let (len, _) = tokio::time::timeout(IN_TIME, s.recv_from(&mut buf))
            .await
            .expect("answered")
            .unwrap();
        assert_eq!(ice::get_transaction_id(&buf[..len]), Some([n; 12]));
        from.push(s);
        // (Read as they come: a full channel would hide a ninth.)
        while let Ok(r) = rx.peer_rx.try_recv() {
            named.push(r.addr);
        }
    }
    let first: Vec<SocketAddr> = from[..8].iter().map(|s| s.local_addr().unwrap()).collect();
    assert_eq!(named, first);
    // The 33rd address's DTLS is dropped, the 32nd's taken.
    for (n, s) in from.iter().enumerate().rev().take(2) {
        s.send_to(&[22, 254, 253, n as u8], rx.to).await.unwrap();
    }
    assert_eq!(poll(&rx.dtls_rx).await, [22, 254, 253, 31]);
    rx.task.abort();
}

/// Forged checks get no answer and off-path DTLS goes nowhere, and a flood
/// of either writes three lines to the log, not one each.
#[tokio::test]
async fn a_flood_of_strangers_is_ignored_and_logged_three_times() {
    let (log, _guard) = capture();
    let rx = start_rx().await;
    let stranger = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    // (Signed with a password made here, not with ours.)
    let other = uuid::Uuid::new_v4().simple().to_string();
    let forged =
        ice::build_ice_binding_request(&[7; 12], "local:them", other.as_bytes(), 1, true, 9);
    for _ in 0..10 {
        stranger.send_to(&forged, rx.to).await.unwrap();
        stranger.send_to(&[22, 254, 253, 0], rx.to).await.unwrap();
    }
    rx.played().await;
    let got = stranger.try_recv_from(&mut [0; 1500]).map_err(|e| e.kind());
    assert_eq!(got, Err(std::io::ErrorKind::WouldBlock), "an answer");
    assert!(rx.dtls_rx.try_recv().is_err());
    let from = stranger.local_addr().unwrap().to_string();
    for what in [
        "a check we didn't answer",
        "DTLS from an address ICE didn't check",
    ] {
        let lines = log.lines(what);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(lines.iter().all(|l| l.contains(&from)), "{lines:?}");
    }
    rx.task.abort();
}

/// What is kept for a stream goes when SRTP lets the stream go: back after
/// 64 others, it starts clean (its gap isn't concealed), and the reports
/// had room for every one.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_stream_srtp_let_go_starts_clean() {
    let mut reports = None;
    let mut rx = start_rx_set(|c| {
        c.opus_pt = Some(OPUS);
        reports = Some(c.reports.clone());
    })
    .await;
    let reports = reports.unwrap();
    let f = opus_frame();
    rx.on(1, OPUS, 100, &f).await;
    assert_eq!(rx.played().await, [FRAME]);
    // (Each from a sender of its own: one end's SRTP sends few streams.)
    let ours = std::mem::replace(
        &mut rx.peer_srtp,
        srtp::SrtpStreams::new(&material(2), &material(1)).unwrap(),
    );
    for ssrc in 2..2 + srtp::MAX_STREAMS as u32 {
        rx.peer_srtp = srtp::SrtpStreams::new(&material(2), &material(1)).unwrap();
        rx.on(ssrc, OPUS, 100, &f).await;
        assert_eq!(rx.played().await, [FRAME], "stream {ssrc}");
    }
    rx.peer_srtp = ours;
    rx.on(1, OPUS, 103, &f).await;
    assert_eq!(rx.played().await, [FRAME], "nothing concealed");
    // Kept, it does conceal.
    rx.on(1, OPUS, 105, &f).await;
    assert_eq!(rx.played().await, [2 * FRAME]);
    let r = reports.lock().unwrap();
    assert_eq!((r.len(), r.refused), (srtp::MAX_STREAMS, 0));
    rx.task.abort();
}

/// Video goes by a receive slot's SSRC range: H.264 or Teams' X-H264UC on a
/// camera's, the presenter's screen on the sharing line's. Another payload
/// type in the range (retransmission) or an SSRC in none goes nowhere. Each
/// counts on its own line, for call health and our report blocks.
#[tokio::test]
async fn video_is_routed_by_its_slots_ssrcs() {
    let stream = |key: &str, pt: u8, range| VideoStream {
        pt: Arc::new(std::sync::atomic::AtomicU8::new(pt)),
        rx: Arc::new(webrtc_video::VideoReceiver::start(key)),
        ssrc: Arc::new(std::sync::atomic::AtomicU32::new(0)),
        range: Some(Arc::new(std::sync::atomic::AtomicU64::new(pack_range(
            range,
        )))),
    };
    let slot = stream("loop-test-slot", PT_H264_OFFER, (100, 199));
    let share = stream("share", PT_H264_SHARE_OFFER, (300, 399));
    let mut kept = None;
    let mut rx = start_rx_set(|c| {
        c.video = vec![slot.clone(), share.clone()];
        kept = Some((c.reports.clone(), c.health.clone()));
    })
    .await;
    let (reports, health) = kept.unwrap();
    let seen = || {
        let of = |v: &VideoStream| v.ssrc.load(Ordering::Relaxed);
        (of(&slot), of(&share))
    };
    for (ssrc, pt, now) in [
        (150, PT_X_H264UC, (150, 0)),
        (151, PT_H264_OFFER, (151, 0)),
        (152, PT_RTX_OFFER, (151, 0)),
        (999, PT_X_H264UC, (151, 0)),
        (999, PT_H264_OFFER, (151, 0)),
        (350, PT_H264_SHARE_OFFER, (151, 350)),
        // The camera's type on the sharing line's range isn't its.
        (351, PT_H264_OFFER, (151, 350)),
    ] {
        rx.on(ssrc, pt, 1, &[0x41, 0x9a, 1, 2]).await;
        assert_eq!(rx.played().await, [0usize; 0]);
        assert_eq!(seen(), now, "{ssrc} as {pt}");
    }
    let at = std::time::Instant::now();
    let blocks = |line| -> Vec<u32> {
        let mut r = reports.lock().unwrap();
        let b = r.take_blocks(line, at, Via::ReceiverReport);
        b.iter().map(|b| b.ssrc).collect()
    };
    assert_eq!(blocks(Line::Camera), [150, 151]);
    assert_eq!(blocks(Line::Share), [350]);
    let count = |kind, ssrc| health.stream(kind, ssrc).packets.load(Ordering::Relaxed);
    assert_eq!(count(Kind::ShareRecv, 350), 1);
    assert_eq!(count(Kind::VideoRecv, 350), 0);
    assert_eq!(count(Kind::VideoRecv, 151), 1);
    rx.task.abort();
}

/// The report blocks' table full, further streams aren't counted, and the
/// log says so ever more rarely, not for every packet.
#[test]
fn streams_past_the_report_tables_room_are_refused() {
    let (log, _guard) = capture();
    let reports = recv_report::shared();
    let at = std::time::Instant::now();
    let max = recv_report::MAX_SOURCES as u32;
    for ssrc in 0..max + 7 {
        count_received(&reports, Line::Audio, (ssrc, 1, 0), 48_000, at);
    }
    // One that has its place still counts.
    count_received(&reports, Line::Audio, (3, 2, 960), 48_000, at);
    let r = reports.lock().unwrap();
    assert_eq!((r.len(), r.refused), (recv_report::MAX_SOURCES, 7));
    let said = log.lines("no room for another stream");
    assert_eq!(said.len(), 3, "the 1st, 2nd and 4th: {said:?}");
}

/// A sender report too short for its own header has no blocks, whatever it
/// claims, and the report after it is read.
#[test]
fn a_sender_report_without_room_for_blocks_has_none() {
    let short = [0x9f, 200, 0, 1, 0, 0, 0, 1];
    assert!(report_blocks(&short).is_empty());
    let real = receiver_report(1, 50, 10, 2, 99);
    let both = [short.as_slice(), &real].concat();
    assert_eq!(report_block(&both, 50), Some((10, 2, 1234, 99)));
    assert_eq!(report_blocks(&both).len(), 1);
}

// ---- Sending video ----

/// A video line's forwarder and the peer it sends to.
struct Fwd {
    tx: mpsc::UnboundedSender<Vec<u8>>,
    peer: UdpSocket,
    peer_srtp: srtp::SrtpStreams,
    task: tokio::task::JoinHandle<()>,
}

async fn forward(
    kind: Kind,
    line: Option<Arc<webrtc_video::RtpLine>>,
    probes: bool,
    reports: recv_report::Shared,
) -> Fwd {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let (ours, theirs) = (material(31), material(32));
    let srtp = Arc::new(Mutex::new(Some(
        srtp::SrtpStreams::new(&ours, &theirs).unwrap(),
    )));
    let (tx, rx) = mpsc::unbounded_channel();
    let bwe = probes.then(|| send_bwe::shared(crate::calling::twcc::EXTENSION_ID));
    let task = tokio::spawn(forward_video(
        rx,
        Arc::new(MediaSocket::from(socket)),
        peer.local_addr().unwrap().into(),
        srtp,
        kind,
        OUR_VIDEO,
        bwe,
        line,
        None,
        reports,
        HoldGate::new(Arc::new(AtomicBool::new(false)), None),
    ));
    Fwd {
        tx,
        peer,
        peer_srtp: srtp::SrtpStreams::new(&theirs, &ours).unwrap(),
        task,
    }
}

impl Fwd {
    /// The next packet the peer gets: RTP, or the plain RTCP.
    async fn next(&mut self) -> std::result::Result<rtp::RtpPacket, Vec<u8>> {
        let mut buf = [0u8; 1500];
        let (n, _) = tokio::time::timeout(IN_TIME, self.peer.recv_from(&mut buf))
            .await
            .expect("another packet comes")
            .unwrap();
        if buf[1] == 200 {
            return Err(self.peer_srtp.unprotect_rtcp(&buf[..n]).unwrap());
        }
        Ok(rtp::decode(&self.peer_srtp.unprotect(&buf[..n]).unwrap()).unwrap())
    }

    /// The next RTP packet.
    async fn media(&mut self) -> rtp::RtpPacket {
        loop {
            if let Ok(p) = self.next().await {
                return p;
            }
        }
    }
}

/// `n` packets of 1100 bytes on `line`, the last ending a frame.
fn frame(line: &webrtc_video::RtpLine, n: usize) -> Vec<Vec<u8>> {
    let packet = |i| {
        let mut p = rtp::encode(
            PT_H264_OFFER,
            line.take_seq(),
            90_000,
            OUR_VIDEO,
            &[0x41; 1088],
        );
        if i + 1 == n {
            p[1] |= 0x80;
        }
        p
    };
    (0..n).map(packet).collect()
}

/// A sender that ends (the camera turned off) with packets still paced in
/// the queue: they all go out, in order, and then the forwarder ends.
#[tokio::test]
async fn what_a_stopped_camera_left_queued_still_goes_out() {
    let line = webrtc_video::RtpLine::new(OUR_VIDEO);
    line.set_target_kbps(600);
    let mut f = forward(
        Kind::VideoSend,
        Some(line.clone()),
        false,
        recv_report::shared(),
    )
    .await;
    let packets = frame(&line, 30);
    let want: Vec<u16> = packets
        .iter()
        .map(|p| u16::from_be_bytes([p[2], p[3]]))
        .collect();
    for p in packets {
        f.tx.send(p).unwrap();
    }
    let (tx, _) = mpsc::unbounded_channel();
    drop(std::mem::replace(&mut f.tx, tx));
    let mut got = Vec::new();
    while got.len() < 30 {
        got.push(f.media().await.sequence_number);
    }
    assert_eq!(got, want);
    tokio::time::timeout(IN_TIME, f.task)
        .await
        .unwrap()
        .unwrap();
}

/// A bandwidth probe waits for the packets already queued behind the frame
/// just sent: it follows the last of them.
#[tokio::test]
async fn a_probe_waits_for_the_frames_queued_before_it() {
    let line = webrtc_video::RtpLine::new(OUR_VIDEO);
    line.set_target_kbps(600);
    let mut f = forward(
        Kind::VideoSend,
        Some(line.clone()),
        true,
        recv_report::shared(),
    )
    .await;
    // The first frame leaves at once; the second is paced after it.
    for p in [frame(&line, 19), frame(&line, 8)].concat() {
        f.tx.send(p).unwrap();
    }
    let mut last = 0;
    for n in 0..27 {
        let p = f.media().await;
        assert!(!p.padding, "a probe after {n} of 27 packets");
        last = p.sequence_number;
    }
    let probe = f.media().await;
    assert!(probe.padding && probe.payload.is_empty(), "the probe");
    assert_eq!(probe.sequence_number, last.wrapping_add(1));
    f.task.abort();
}

/// The shared screen's sender reports carry the blocks of the sharing line
/// we receive, not the camera's.
#[tokio::test]
async fn a_shared_screens_reports_are_on_the_sharing_line() {
    let reports = recv_report::shared();
    let at = std::time::Instant::now();
    count_received(&reports, Line::Camera, (61, 1, 0), 90_000, at);
    count_received(&reports, Line::Share, (62, 1, 0), 90_000, at);
    let line = webrtc_video::RtpLine::new(OUR_VIDEO);
    let mut f = forward(Kind::ShareSend, Some(line.clone()), false, reports.clone()).await;
    let sr = loop {
        f.tx.send(frame(&line, 1).remove(0)).unwrap();
        if let Err(sr) = f.next().await {
            break sr;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(u32::from_be_bytes([sr[4], sr[5], sr[6], sr[7]]), OUR_VIDEO);
    assert!(report_block(&sr, 62).is_some());
    assert!(report_block(&sr, 61).is_none(), "the camera line's");
    let camera = reports
        .lock()
        .unwrap()
        .take_blocks(Line::Camera, at, Via::ReceiverReport);
    assert_eq!(camera.len(), 1, "still to report on");
    f.task.abort();
}

/// A video packet that can't be sealed (no keys) or sent (the socket
/// refuses it) isn't counted, so no report claims it and no probe is
/// numbered after it; one that goes is.
#[tokio::test]
async fn video_that_never_left_is_not_counted() {
    let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let to: Route = peer.local_addr().unwrap().into();
    // Port 0 is no address to send to.
    let nowhere = Route::direct(SocketAddr::from(([127, 0, 0, 1], 0)));
    let socket = MediaSocket::from(socket);
    let keys = || srtp::SrtpStreams::new(&material(1), &material(2)).unwrap();
    let health = call_health::Media::default().stream(Kind::VideoSend, OUR_VIDEO);
    let mut p = rtp::encode(PT_H264_OFFER, 41, 90_000, OUR_VIDEO, &[7; 100]);
    p[1] |= 0x80;
    let mut sent = SentVideo::default();
    for (srtp, peer) in [(None, to), (Some(keys()), nowhere)] {
        let srtp = Mutex::new(srtp);
        sent.send(p.clone(), true, &socket, peer, &srtp, None, &health)
            .await;
        assert_eq!((sent.packets, sent.octets, sent.last_pt), (0, 0, None));
        assert!(!sent.frame_done);
        assert_eq!(health.packets.load(Ordering::Relaxed), 0);
    }
    let srtp = Mutex::new(Some(keys()));
    sent.send(p, true, &socket, to, &srtp, None, &health).await;
    assert_eq!((sent.packets, sent.octets), (1, 100));
    assert_eq!((sent.last_pt, sent.last_seq), (Some(PT_H264_OFFER), 41));
    assert!(sent.frame_done);
    assert_eq!(health.packets.load(Ordering::Relaxed), 1);
}

/// On a line that resends, a probe gives way to media numbered since the
/// last packet sent: nothing of it goes, and the numbering stays.
#[tokio::test]
async fn a_probe_gives_way_to_media_numbered_meanwhile() {
    let socket = MediaSocket::from(Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap()));
    let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let to: Route = peer.local_addr().unwrap().into();
    let srtp = Mutex::new(Some(
        srtp::SrtpStreams::new(&material(1), &material(2)).unwrap(),
    ));
    let bwe = send_bwe::shared(crate::calling::twcc::EXTENSION_ID);
    let line = webrtc_video::RtpLine::new(OUR_VIDEO);
    let resend = rtx::Resender::new(OUR_VIDEO);
    resend.set_payload_type(PT_H264_OFFER, Some(PT_RTX_OFFER));
    let last = line.take_seq();
    let probe = async |id| {
        let cluster = send_bwe::ProbeCluster {
            id,
            bps: 5_000_000.0,
            packets: 3,
        };
        let after = (last, 90_000);
        let rtx = Some(&*resend);
        let pt = PT_H264_OFFER;
        send_probe(cluster, &line, pt, after, &socket, to, &srtp, &bwe, rtx).await
    };
    let arrived = || {
        let mut buf = [0u8; 1500];
        std::iter::from_fn(|| peer.try_recv_from(&mut buf).ok()).count()
    };
    // The camera numbered its next packet, which waits to be sent.
    line.take_seq();
    assert_eq!(probe(1).await, last);
    peer.writable().await.unwrap();
    assert_eq!(arrived(), 0);
    assert_eq!(line.take_seq(), last.wrapping_add(2), "no number taken");
}

// ---- Sending audio ----

/// The peer's packets that came so far.
fn arrived(tx: &Tx) -> usize {
    let mut buf = [0u8; 1500];
    std::iter::from_fn(|| tx.peer.try_recv_from(&mut buf).ok()).count()
}

/// Nothing goes out, and nothing counts as sent, before the call has both a
/// peer and its keys, sender reports included; with both, audio starts.
#[tokio::test(start_paused = true)]
async fn no_audio_goes_before_the_peer_and_the_keys() {
    let mut kept = None;
    let mut tx = start_tx_set(|c| kept = Some((c.remote.clone(), c.srtp.clone()))).await;
    let (remote, srtp) = kept.unwrap();
    let (to, keys) = (remote.lock().await.take(), srtp.lock().await.take());
    // More than 250 packets' time: a sender report's turn comes too.
    let while_ = Duration::from_secs(6);
    tokio::time::sleep(while_).await;
    *remote.lock().await = to;
    tokio::time::sleep(while_).await;
    assert_eq!(arrived(&tx), 0, "without keys");
    *remote.lock().await = None;
    *srtp.lock().await = keys;
    tokio::time::sleep(while_).await;
    assert_eq!(arrived(&tx), 0, "without a peer");
    assert_eq!(tx.stats.lock().await.packets_sent, 0);
    *remote.lock().await = to;
    assert_eq!(tx.next().await.0.ssrc, OUR_AUDIO);
    until_sent(&tx).await;
    tx.task.abort();
}

/// Waits until the loop counted a packet as sent.
async fn until_sent(tx: &Tx) {
    for _ in 0..100 {
        if tx.stats.lock().await.packets_sent > 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no packet counted as sent");
}

/// Audio the socket refuses isn't counted as sent; the loop goes on and
/// counts once the peer can be reached.
#[tokio::test(start_paused = true)]
async fn audio_that_cant_be_sent_is_not_counted() {
    let mut remote = None;
    let mut tx = start_tx_set(|c| remote = Some(c.remote.clone())).await;
    let remote = remote.unwrap();
    // Port 0 is no address to send to.
    let nowhere = Route::direct(SocketAddr::from(([127, 0, 0, 1], 0)));
    let to = remote.lock().await.replace(nowhere);
    tokio::time::sleep(Duration::from_secs(1)).await;
    let s = *tx.stats.lock().await;
    assert_eq!((s.packets_sent, s.audio_bytes_sent), (0, 0));
    *remote.lock().await = to;
    tx.next().await;
    until_sent(&tx).await;
    tx.task.abort();
}

/// A call with no microphone and no dial-pad tones negotiated still sends:
/// silence, numbered without gaps, and a sender report among it.
#[tokio::test(start_paused = true)]
async fn a_call_without_a_microphone_sends_silence() {
    let mut tx = start_tx_set(|c| {
        c.mic_rx = None;
        c.dtmf = None;
    })
    .await;
    let mut reports = 0;
    let mut next = None;
    for _ in 0..260 {
        let (p, rtcp) = tx.next().await;
        reports += rtcp.len();
        assert_eq!((p.payload_type, p.payload.len()), (0, 160));
        assert!(p.payload.iter().all(|&b| b == 0xFF), "silence");
        assert_eq!(p.sequence_number, next.unwrap_or(p.sequence_number));
        next = Some(p.sequence_number.wrapping_add(1));
    }
    assert!(reports >= 1);
    tx.task.abort();
}

/// A burst from the microphone far over what may wait is cut to its newest
/// frames: what was said first never goes out late, and the log says how
/// many were dropped.
#[tokio::test(start_paused = true)]
async fn a_microphone_burst_is_cut_to_its_newest_frames() {
    let (log, _guard) = capture();
    let mut tx = start_tx_set(|_| {}).await;
    tx.next().await;
    for _ in 0..60 {
        tx.mic.send(vec![6000; FRAME]).unwrap();
    }
    for _ in 0..20 {
        tx.mic.send(vec![0; FRAME]).unwrap();
    }
    for _ in 0..260 {
        let (p, _) = tx.next().await;
        assert!(p.payload.iter().all(|&b| b == 0xFF), "an old frame went");
    }
    let said = log.lines("microphone queue cut to the newest frames");
    assert_eq!(said.len(), 1, "{said:?}");
    let dropped: usize = said[0]
        .split("dropped=")
        .nth(1)
        .and_then(|d| d.split(' ').next()?.parse().ok())
        .unwrap();
    assert!((60..80).contains(&dropped), "{said:?}");
    tx.task.abort();
}
