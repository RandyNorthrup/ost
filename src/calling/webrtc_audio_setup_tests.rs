// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! A call's negotiation and set-up (TASK-0657.03): which of the peer's
//! addresses are checked and which wins, what the DTLS handshake refuses,
//! what a meeting's session opens with its media processor, and what our
//! answers and re-offers turn down. The media processor is a session of our
//! own whose answer is written as a processor's.

use super::*;
use crate::calling::call_health::Kind;
use crate::calling::datachannel::{self, Datagrams};
use crate::calling::datapacket;
use crate::calling::mcp;
use crate::calling::meeting_media as mm;
use crate::calling::turn::loopback::{self, LoopbackTurn};
use serde_json::{Value, json};
use tokio::sync::mpsc::UnboundedReceiver;

/// How long anything here may take before the test says it never came.
const IN_TIME: Duration = Duration::from_secs(20);

/// Waits until `done` (its state comes from the call's own tasks).
async fn until(what: &str, mut done: impl FnMut() -> bool) {
    let end = std::time::Instant::now() + IN_TIME;
    while !done() {
        assert!(std::time::Instant::now() < end, "never came: {what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// `sdp`'s line `mid`. (A failure names the line only: an SDP has the call's
/// session id in it.)
fn line<'a>(sdp: &'a str, mid: &str) -> &'a str {
    section_with_mid(sdp, mid).unwrap_or_else(|| panic!("no line {mid}"))
}

/// Whether `section` has the attribute line `attr`.
fn has(section: &str, attr: &str) -> bool {
    section.lines().any(|l| l.trim_end() == attr)
}

fn bundle(sdp: &str) -> Vec<&str> {
    sdp.lines()
        .find_map(|l| l.trim_end().strip_prefix("a=group:BUNDLE "))
        .map(|l| l.split(' ').collect())
        .unwrap_or_default()
}

// ---- A meeting and its media processor ----

/// The stream id and SSRCs our processor gives line `mid`.
fn stream_of(mid: u32) -> i64 {
    400 + i64::from(mid)
}
fn ssrcs_of(mid: u32) -> (u32, u32) {
    (70_000 + 100 * mid, 70_099 + 100 * mid)
}

/// `answer` as a media processor writes it: every line but the audio names
/// its stream, and the receive slots and the sharing line their SSRCs.
fn as_processor(answer: &str) -> String {
    let mut out = String::new();
    let mut mid = 0;
    for l in answer.split_inclusive('\n') {
        if let Some(m) = l.trim_end().strip_prefix("a=mid:") {
            mid = m.parse().unwrap();
            out.push_str(l);
            if mid > 0 {
                out.push_str(&format!("a=x-source-streamid:{}\r\n", stream_of(mid)));
            }
        } else if l.starts_with("a=x-ssrc-range:") && (2..=11).contains(&mid) {
            let (lo, hi) = ssrcs_of(mid);
            out.push_str(&format!("a=x-ssrc-range:{lo}-{hi}\r\n"));
        } else if !l.starts_with("a=ssrc-group:") {
            // (It names its SSRCs by their range alone.)
            out.push_str(l);
        }
    }
    out
}

/// A meeting we joined, its media up.
struct Meeting {
    us: WebRtcAudioSession,
    processor: WebRtcAudioSession,
    /// The processor's answer, as we took it.
    answer: String,
}

/// Joins a meeting whose processor takes our data line, or (`data` false)
/// turns it down. The processor sends its camera on the first receive slot
/// ("2") and its screen on the sharing line.
async fn join(n: u32, data: bool) -> Meeting {
    let (mut la, mut lb) = (local(n, true).await, local(n + 1, true).await);
    la.meeting = true;
    lb.video_ssrc = ssrcs_of(2).0;
    lb.share_ssrc = ssrcs_of(11).0;
    let offer = la.offer_sdp_meeting();
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    let mut answer = as_processor(&lb.answer_sdp_meeting(&offer, &parsed));
    if !data {
        let taken = line(&answer, mm::DATA_MID).to_string();
        let port = taken.split(' ').nth(1).unwrap();
        let refused = taken.replacen(&format!(" {port} "), " 0 ", 1);
        answer = answer.replace(&taken, &refused);
    }
    let (us, processor) = call(la, lb, &offer, &answer).await;
    Meeting {
        us,
        processor,
        answer,
    }
}

/// The processor's end of the data channel: it accepts ours and reads and
/// writes on it. ([`datachannel::open`] is the end that opens one.)
struct Channel {
    to_us: std_mpsc::Sender<Vec<u8>>,
    from_us: UnboundedReceiver<Vec<u8>>,
}

/// Runs the accepting end over `dtls` until its [`Channel`] is dropped.
fn accept_channel(
    mut dtls: impl Datagrams,
    to_us: std_mpsc::Receiver<Vec<u8>>,
    from_us: mpsc::UnboundedSender<Vec<u8>>,
) {
    use sctp_proto::{DatagramEvent, Event, Payload, PayloadProtocolIdentifier, StreamEvent};
    let remote = SocketAddr::from(([127, 0, 0, 1], 5000));
    let mut end = sctp_proto::Endpoint::new(
        Arc::new(sctp_proto::EndpointConfig::new()),
        Some(Arc::new(sctp_proto::ServerConfig::new())),
    );
    let mut assoc = None;
    let mut stream = None;
    let mut buf = vec![0u8; RECV_BUF];
    while !from_us.is_closed() {
        let Ok(got) = dtls.recv(&mut buf) else { return };
        let now = std::time::Instant::now();
        if let Some(n) = got {
            let packet = bytes::Bytes::copy_from_slice(&buf[..n]);
            match (end.handle(now, remote, None, None, packet), &mut assoc) {
                (Some((_, DatagramEvent::NewAssociation(a))), _) => assoc = Some(a),
                (Some((_, DatagramEvent::AssociationEvent(e))), Some(a)) => a.handle_event(e),
                _ => {}
            }
        }
        let Some(a) = &mut assoc else { continue };
        if a.poll_timeout().is_some_and(|t| t <= now) {
            a.handle_timeout(now);
        }
        while let Some(event) = a.poll() {
            let Event::Stream(StreamEvent::Readable { id }) = event else {
                continue;
            };
            stream = Some(id);
            while let Some(chunks) = a.stream(id).unwrap().read_sctp().unwrap() {
                let mut m = vec![0u8; chunks.len()];
                chunks.read(&mut m).unwrap();
                if chunks.ppi != PayloadProtocolIdentifier::Dcep {
                    let _ = from_us.send(m);
                }
            }
        }
        if let Some(id) = stream {
            while let Ok(m) = to_us.try_recv() {
                let mut s = a.stream(id).unwrap();
                s.write_sctp(&m.into(), PayloadProtocolIdentifier::Binary)
                    .unwrap();
            }
        }
        while let Some(t) = a.poll_transmit(now) {
            let Payload::RawEncode(packets) = t.payload else {
                continue;
            };
            for p in packets {
                let _ = dtls.send(&p);
            }
        }
    }
}

/// `peer`'s end of the data channel we open, in the call's DTLS session.
fn channel_at(peer: &WebRtcAudioSession) -> Channel {
    let mut dtls = peer.p2p_dtls.lock().unwrap().take().unwrap();
    dtls.get_mut().wait = datachannel::RECV_WAIT;
    let (to_us, outgoing) = std_mpsc::channel();
    let (incoming, from_us) = mpsc::unbounded_channel();
    std::thread::spawn(move || accept_channel(dtls, outgoing, incoming));
    Channel { to_us, from_us }
}

/// A picture that refers to one that never came.
fn picture(pt: u8, ssrc: u32) -> Vec<u8> {
    rtp::encode(pt, 1, 9000, ssrc, &[0x41, 0x9a, 1, 2, 3])
}

impl Meeting {
    /// The processor's end of the data channel.
    fn channel(&self) -> Channel {
        channel_at(&self.processor)
    }

    /// Sends an RTP packet as the processor, with the call's keys.
    async fn send(&self, rtp: &[u8]) {
        let v = self.processor.video_out.as_ref().unwrap();
        let sealed = v.srtp.lock().await.as_mut().unwrap().protect(rtp).unwrap();
        v.socket.send_to(&sealed, v.peer).await.unwrap();
    }
}

/// Our data source id, as the processor gives it.
const ME: i32 = 7801;

impl Channel {
    /// The processor sends us `message`.
    fn tell(&self, message: Value) {
        let from = mcp::Header {
            seq: 1,
            from: mcp::PROCESSOR_ID,
            to: ME,
        };
        self.to_us.send(mcp::encode(from, &message)).unwrap();
    }

    /// What `read` makes of the first packet of ours it takes.
    async fn next<T>(&mut self, what: &str, read: impl Fn(&[u8]) -> Option<T>) -> T {
        tokio::time::timeout(IN_TIME, async {
            loop {
                let p = self.from_us.recv().await.expect("the channel stays open");
                if let Some(t) = read(&p) {
                    return t;
                }
            }
        })
        .await
        .unwrap_or_else(|_| panic!("never sent: {what}"))
    }

    /// The next message of ours that is `want`ed.
    async fn hear(&mut self, what: &str, want: impl Fn(&Value) -> bool) -> Value {
        self.next(what, |p| mcp::decode(p)?.1.into_iter().find(&want))
            .await
    }

    /// The next real-time text of ours.
    async fn hear_text(&mut self, what: &str) -> Value {
        self.next(what, |p| {
            let m = datapacket::Depacketizer::new().push(p)?;
            (m.data_id == mcp::RTT_DATA_ID).then(|| serde_json::from_slice(&m.payload).unwrap())
        })
        .await
    }
}

/// Whether `m` asks for source `source` on stream `stream`.
fn asks(m: &Value, source: i64, stream: i64) -> bool {
    let c = &m["controlVideoStreaming"]["controlInfo"];
    m["type"] == "sr" && c["sourceId"] == source && c["streamMsid"] == stream
}

/// In a meeting whose processor took our data line, the control plane runs
/// in the call's DTLS session: we introduce ourselves, take the id we're
/// given, ask for the cameras and the screen shown on the streams the
/// processor's answer names, and keep its layer requests apart by stream:
/// the sharing line's for our screen, any other for our camera, the largest
/// layer of several.
#[tokio::test]
async fn a_meetings_control_plane_asks_and_is_asked_by_stream() {
    let m = join(100, true).await;
    assert!(m.us.is_meeting());
    let mut channel = m.channel();
    channel.hear("syn", |v| v["type"] == "syn").await;
    assert_eq!(m.us.data_source_id(), None, "the processor names us");
    channel.tell(json!({ "type": "ack" }));
    until("our id", || m.us.data_source_id() == Some(ME as u32)).await;

    let shown = m.us.show_videos(&[(55, 1280)]);
    assert_eq!(shown[&55], mm::frame_key("2"));
    channel
        .hear("the camera's request", |v| asks(v, 55, stream_of(2)))
        .await;
    m.us.show_share(Some(77));
    channel
        .hear("the screen's request", |v| asks(v, 77, stream_of(11)))
        .await;

    let fs = |c: &crate::calling::webrtc_video::SendControl| c.get().map(|l| l.max_fs);
    let (camera, screen) = (&m.us.send_control, &m.us.share_control);
    let camera_before = fs(camera);
    channel.tell(
        json!({ "type": "vdclc", "sourceId": stream_of(11), "fmtParamsList": [
            "max-br=300;max-fps=1500;max-fs=405",
            "max-br=900;max-fps=1500;max-fs=1620",
            "max-br=600;max-fps=1500;max-fs=920",
        ]}),
    );
    until("the screen's limits", || fs(screen).is_some()).await;
    assert_eq!(fs(screen), Some(1620), "the largest layer");
    assert_eq!(fs(camera), camera_before, "the camera is left alone");
    channel.tell(
        json!({ "type": "vdclc", "sourceId": stream_of(1), "fmtParamsList":
            ["max-br=300;max-fps=1500;max-fs=405"] }),
    );
    until("the camera's limits", || fs(camera) == Some(405)).await;
    assert_eq!(fs(screen), Some(1620), "the screen is left alone");
}

/// A layer request's keyframe goes to the line it names, only when it asks
/// for one, and is nothing while that line sends nothing; a request we
/// can't read sets no limits.
#[tokio::test]
async fn a_layer_request_asks_only_its_own_line_for_a_keyframe() {
    let m = join(102, true).await;
    let ask = |stream: u32, layer: &str| {
        m.us.video_control.as_ref().unwrap()(stream_of(stream), &[layer.to_string()]);
    };
    // The camera is off: nothing to flag, and nothing breaks.
    m.us.control_video(stream_of(1), "max-br=300;max-fps=1500;max-fs=405");
    // Both lines send now.
    let (camera, screen) = (Arc::new(AtomicBool::new(false)), Arc::default());
    let on = |v: &VideoOut, flag: &Arc<AtomicBool>| {
        *v.keyframe_req.lock().unwrap() = Some(flag.clone());
    };
    on(m.us.video_out.as_ref().unwrap(), &camera);
    on(&m.us.share_out.as_ref().unwrap().0, &screen);
    let flagged = || {
        (
            camera.load(Ordering::Relaxed),
            screen.load(Ordering::Relaxed),
        )
    };

    ask(11, "KeyFrame=0;max-br=300;max-fps=1500;max-fs=405");
    ask(11, "max-br=300;max-fps=1500;max-fs=406");
    assert_eq!(flagged(), (false, false), "no keyframe asked for");
    ask(11, "KeyFrame=1;something-else=5");
    assert_eq!(flagged(), (false, false), "not a layer");
    assert_eq!(m.us.share_control.get().map(|l| l.max_fs), Some(406));
    ask(11, "KeyFrame=1;max-br=300;max-fps=1500;max-fs=405");
    assert_eq!(flagged(), (false, true));
    m.us.control_video(stream_of(1), "max-br=300;max-fps=1500;max-fs=405");
    assert_eq!(flagged(), (true, true), "Teams' request for a stream");
}

/// A processor that turns our data line down: the meeting's media runs
/// without a control plane, and nothing opens one later (a 1:1 call's data
/// line isn't a meeting's).
#[tokio::test]
async fn a_meeting_without_a_data_line_has_no_control_plane() {
    let m = join(104, false).await;
    assert!(m.us.meeting && !m.us.is_meeting());
    assert!(m.us.show_videos(&[(55, 1280)]).is_empty());
    assert_eq!(m.us.data_source_id(), None);
    // Asked for one as a 1:1 peer would, by its answer or a re-offer.
    let asked = with_data_offer(&m.answer, true, 4000)
        .replace("a=mid:9\r\na=label:data", "a=mid:99\r\na=label:data");
    let asked = asked.replacen("a=group:BUNDLE ", "a=group:BUNDLE 99 ", 1);
    assert_eq!(offered_data_line(&asked), Some(("99".into(), true)));
    m.us.open_answered_data_line(&asked, &asked);
    assert!(!m.us.send_real_time_text("hi"), "opened by an answer");
    let answer = m.us.answer_reoffer(&asked).unwrap();
    assert!(line(&answer, "99").starts_with("m=x-data 0 "), "{answer}");
    assert!(!bundle(&answer).contains(&"99"), "{answer}");
    assert!(!m.us.send_real_time_text("hi"), "opened by a re-offer");
}

/// A processor's re-offer may number the receive slots and the sharing line
/// anew: their video is taken from the new SSRCs, and what is shown is
/// asked for again on the new streams.
#[tokio::test]
async fn a_processors_reoffer_moves_the_receive_slots() {
    let m = join(106, true).await;
    let mut channel = m.channel();
    channel.hear("syn", |v| v["type"] == "syn").await;
    channel.tell(json!({ "type": "ack" }));
    m.us.show_videos(&[(55, 1280)]);
    channel
        .hear("the camera's request", |v| asks(v, 55, stream_of(2)))
        .await;

    let (lo, hi) = ssrcs_of(2);
    let (slo, shi) = ssrcs_of(11);
    let moved = m
        .answer
        .replace(&format!("range:{lo}-{hi}"), "range:91000-91099")
        .replace(&format!("range:{slo}-{shi}"), "range:92000-92099")
        .replace(&format!("streamid:{}\r", stream_of(2)), "streamid:902\r");
    // What came of a stream, as the call's health counts it. (The camera's
    // comes as X-H264UC, which a slot takes too: H.264 that no slot names
    // goes to the meeting's own camera line and would be counted as well.)
    let taken = |kind: Kind, ssrc: u32| {
        let stream = m.us.health().stream(kind, ssrc);
        stream.packets.load(Ordering::Relaxed)
    };
    m.send(&picture(PT_X_H264UC, lo)).await;
    m.send(&picture(PT_H264_SHARE_OFFER, slo)).await;
    until("the screen, where it was", || {
        taken(Kind::ShareRecv, slo) == 1
    })
    .await;
    assert_eq!(taken(Kind::VideoRecv, lo), 1, "the camera, where it was");

    let answer = m.us.answer_reoffer(&moved).unwrap();
    let still = ssrcs_of(3).0;
    for (pt, ssrc) in [
        (PT_X_H264UC, hi),
        (PT_H264_SHARE_OFFER, shi),
        (PT_X_H264UC, 91_000),
        (PT_H264_SHARE_OFFER, 92_099),
        (PT_X_H264UC, still),
    ] {
        m.send(&picture(pt, ssrc)).await;
    }
    // (The last one sent: those before it have been read too.)
    until("a slot that didn't move", || {
        taken(Kind::VideoRecv, still) == 1
    })
    .await;
    assert_eq!(taken(Kind::VideoRecv, 91_000), 1, "the slot's new range");
    assert_eq!(taken(Kind::ShareRecv, 92_099), 1, "the screen's new range");
    assert_eq!(taken(Kind::VideoRecv, hi), 0, "the slot's old range");
    assert_eq!(taken(Kind::ShareRecv, shi), 0, "the screen's old range");
    // Our side of the slot only receives, whatever the offer names.
    assert!(has(line(&answer, "2"), "a=recvonly"), "{answer}");
    channel
        .hear("the request on the new stream", |v| asks(v, 55, 902))
        .await;
}

/// Video that can't be shown yet (no keyframe came) asks its sender for
/// one, by the SSRC it came from: the presenter's screen on the sharing
/// line, a camera on its receive slot.
#[tokio::test]
async fn undecodable_video_asks_the_stream_it_came_on_for_a_keyframe() {
    let m = join(108, true).await;
    let (camera, screen): (Arc<AtomicBool>, Arc<AtomicBool>) = Default::default();
    let theirs = &m.processor;
    let camera_out = theirs.video_out.as_ref().unwrap();
    let screen_out = &theirs.share_out.as_ref().unwrap().0;
    *camera_out.keyframe_req.lock().unwrap() = Some(camera.clone());
    *screen_out.keyframe_req.lock().unwrap() = Some(screen.clone());
    m.send(&picture(PT_H264_SHARE_OFFER, screen_out.ssrc)).await;
    until("the screen's PLI", || screen.load(Ordering::Relaxed)).await;
    assert!(
        !camera.load(Ordering::Relaxed),
        "nothing came of the camera"
    );
    m.send(&picture(PT_H264_OFFER, camera_out.ssrc)).await;
    until("the camera's PLI", || camera.load(Ordering::Relaxed)).await;
}

/// The mix's contributing sources are reported as who speaks, and nobody
/// once they stop.
#[tokio::test]
async fn a_meetings_speakers_are_reported_as_they_change() {
    let m = join(110, true).await;
    let mut hub = crate::event_hub::subscribe();
    const TALKER: u32 = 0x00C0_FFEE;
    let mut p = rtp::encode(PT_OPUS, 1, 960, 1234, &[0xF8, 0xFF, 0xFE]);
    p[0] |= 1;
    p.splice(12..12, TALKER.to_be_bytes());
    m.send(&p).await;
    let mut next = async || loop {
        let Ok(e) = tokio::time::timeout(IN_TIME, hub.recv())
            .await
            .expect("the speakers are reported")
        else {
            continue;
        };
        let v: Value = serde_json::from_str(&e.json).unwrap_or_default();
        if v["callAgentPath"] == "ost/activeSpeakers/" {
            return v["body"]["sourceIds"].clone();
        }
    };
    // (Other tests' meetings report on the same hub; none has this talker.)
    while next().await != json!([TALKER]) {}
    while next().await != json!([]) {}
}

/// Spatial audio in a meeting: our re-offer lists x-much2 first when asked
/// for and leaves it out when given up, and what the processor sends from
/// then on goes by its answer, not by what we asked.
#[tokio::test]
async fn a_meeting_renegotiates_each_speakers_own_audio() {
    let m = join(112, true).await;
    let much = crate::calling::much::PAYLOAD_TYPE.to_string();
    let formats = |sdp: &str| -> Vec<String> {
        let l = line(sdp, "0").lines().next().unwrap();
        l.split(' ').skip(3).map(str::to_string).collect()
    };
    // Asked for, the answer without it: still the mix.
    let offer = m.us.reoffer(Reoffer::Unmixed(true)).unwrap();
    assert_eq!(formats(&offer)[0], much, "{offer}");
    let refused = with_unmixed(&offer, false);
    let taken = m.us.take_reoffer_answer(&refused).unwrap();
    assert_eq!(taken, (Reoffer::Unmixed(true), false));
    assert!(!m.us.unmixed());
    // Taken.
    let offer = m.us.reoffer(Reoffer::Unmixed(true)).unwrap();
    let taken = m.us.take_reoffer_answer(&offer).unwrap();
    assert_eq!(taken, (Reoffer::Unmixed(true), true));
    assert!(m.us.unmixed());
    // Given up.
    let offer = m.us.reoffer(Reoffer::Unmixed(false)).unwrap();
    assert!(!formats(&offer).contains(&much), "{offer}");
    let taken = m.us.take_reoffer_answer(&offer).unwrap();
    assert_eq!(taken, (Reoffer::Unmixed(false), true));
    assert!(!m.us.unmixed());
}

/// Our first offer lists each speaker's own audio ahead of the mix only in
/// a meeting, with spatial audio on and a speaker that can play it. (Those
/// two are the whole process's, so the test runs in one of its own.)
#[test]
fn a_meetings_offer_asks_for_each_speakers_own_audio_when_it_can_be_heard() {
    let (_, module) = module_path!().split_once("::").unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "--ignored", "--nocapture"])
        .arg(format!(
            "{module}::a_meetings_offer_with_spatial_audio_child"
        ))
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{said}");
    assert!(
        said.contains("1 passed"),
        "the child test didn't run: {said}"
    );
}

#[tokio::test]
#[ignore = "run by a_meetings_offer_asks_for_each_speakers_own_audio_when_it_can_be_heard, in a child process"]
async fn a_meetings_offer_with_spatial_audio_child() {
    use crate::calling::{much, spatial};
    let mut l = local(152, true).await;
    l.meeting = true;
    let first = |sdp: &str| -> u8 {
        let formats = line(sdp, "0").lines().next().unwrap();
        formats.split(' ').nth(3).unwrap().parse().unwrap()
    };
    let mix = first(&l.offer_sdp_meeting());
    assert_ne!(mix, much::PAYLOAD_TYPE, "spatial audio is off");
    spatial::set_enabled(true);
    assert_eq!(first(&l.offer_sdp_meeting()), mix, "not on this speaker");
    spatial::set_capable(true);
    assert_eq!(first(&l.offer_sdp_meeting()), much::PAYLOAD_TYPE);
    // One person's audio is that person's already.
    l.meeting = false;
    assert_eq!(first(&l.offer_sdp()), mix, "a 1:1 call");
}

// ---- Finding the peer ----

/// `answer` with `candidates` ahead of the peer's own.
fn with_candidates(answer: &str, candidates: &[String]) -> String {
    let lines: String = candidates
        .iter()
        .map(|c| format!("a=candidate:{c}\r\n"))
        .collect();
    answer.replacen("a=candidate:", &format!("{lines}a=candidate:"), 1)
}

/// Both sides of an audio call: A's media, its offer, B's media and answer.
async fn audio_pair(n: u32) -> (LocalAudio, String, LocalAudio, String) {
    let (la, lb) = (local(n, false).await, local(n + 1, false).await);
    let offer = la.offer_sdp();
    let answer = lb.answer_sdp(&WebRtcOffer::parse(&offer).unwrap());
    (la, offer, lb, answer)
}

/// A TURN client with an allocation on `relay`.
async fn allocation(relay: &LoopbackTurn) -> crate::calling::turn::TurnClient {
    crate::calling::turn::allocate_at(&relay.udp(), loopback::USER, loopback::pass())
        .await
        .unwrap()
}

/// Only the peer's UDP candidates for our one component are checked,
/// straight or through our relay: a TCP one or one for component 2 gets
/// nothing, though it comes first.
#[tokio::test]
async fn only_udp_candidates_of_our_component_are_checked() {
    for relayed in [false, true] {
        let relay = LoopbackTurn::start();
        let (mut la, lb) = (local(120, false).await, local(121, false).await);
        if relayed {
            let client = allocation(&relay).await;
            la.candidates = vec![crate::calling::relays::relay_candidate(&client).unwrap()];
            la.relay = Some(client);
            la.relay_only = true;
        }
        let offer = la.offer_sdp();
        let answer = lb.answer_sdp(&WebRtcOffer::parse(&offer).unwrap());
        let decoy = || std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let (tcp, second) = (decoy(), decoy());
        let port = |s: &std::net::UdpSocket| s.local_addr().unwrap().port();
        let answer = with_candidates(
            &answer,
            &[
                format!("8 1 TCP-PASS 2130706431 127.0.0.1 {} typ host", port(&tcp)),
                format!("9 2 UDP 2130706431 127.0.0.1 {} typ host", port(&second)),
            ],
        );
        assert_eq!(WebRtcOffer::parse(&answer).unwrap().candidates.len(), 3);
        let (a, _b) = call(la, lb, &offer, &answer).await;
        assert_eq!(a.route().await.unwrap().relayed, relayed);
        for (s, what) in [(&tcp, "TCP"), (&second, "component 2")] {
            s.set_nonblocking(true).unwrap();
            let got = s.recv_from(&mut [0; 1500]);
            let kind = got.map_err(|e| e.kind());
            assert_eq!(kind, Err(std::io::ErrorKind::WouldBlock), "{what}");
        }
    }
}

/// When the first path to answer isn't the best the peer named, a better
/// one that answers a moment later is taken, and a worse one isn't. (The
/// worse one's address is a TCP candidate's too: that priority isn't its.)
#[tokio::test]
async fn a_better_path_answering_a_moment_later_is_taken() {
    let (la, offer, lb, answer) = audio_pair(122).await;
    let first = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let worse = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let (p1, p2) = (
        first.local_addr().unwrap().port(),
        worse.local_addr().unwrap().port(),
    );
    let relay = "typ relay raddr 0.0.0.0 rport 9";
    let answer = with_candidates(
        &answer,
        &[
            format!("5 1 UDP 200 127.0.0.1 {p1} {relay}"),
            format!("6 1 TCP-PASS 2130706431 127.0.0.1 {p2} typ host"),
            format!("7 1 UDP 100 127.0.0.1 {p2} {relay}"),
        ],
    );
    let host = lb.socket.local_addr().unwrap();
    let pwd = lb.pwd.clone();
    let (theirs, ours) = (
        WebRtcOffer::parse(&answer).unwrap(),
        WebRtcOffer::parse(&offer).unwrap(),
    );
    let (a, b) = tokio::join!(WebRtcAudioSession::start_as_offerer(la, theirs), async {
        // The peer's low-priority addresses answer in turn; only then
        // does its host one.
        let mut buf = [0u8; 1500];
        for s in [&first, &worse] {
            let (n, from) = s.recv_from(&mut buf).await.unwrap();
            assert!(ice::answer_check(s, &buf[..n], from, &pwd).await);
        }
        WebRtcAudioSession::start(lb, ours).await
    });
    let a = a.expect("the call runs on the best path");
    assert_eq!(a.route().await, Some(Route::direct(host)));
    drop(b.unwrap());
}

/// Our relay asks for no permission, and sends nothing, when the peer names
/// no address of its family; the call still connects from our host address.
#[tokio::test]
async fn a_relay_is_left_alone_without_an_address_of_its_family() {
    let relay = LoopbackTurn::start();
    let client = allocation(&relay).await;
    let (mut la, offer, lb, answer) = audio_pair(124).await;
    la.relay = Some(client);
    // B names only an IPv6 address, and finds A itself.
    let answer = answer.replace(" 127.0.0.1 ", " ::1 ");
    assert!(answer.contains(" ::1 "), "{answer}");
    let host = lb.socket.local_addr().unwrap();
    let (a, _b) = call(la, lb, &offer, &answer).await;
    assert_eq!(a.route().await, Some(Route::direct(host)));
    let counts = relay.counts();
    assert_eq!((counts.permissions, counts.to_peers), (0, 0), "{counts:?}");
}

/// A relay that refuses the channel still carries the call: its media goes
/// on in Send indications, both ways.
#[cfg(feature = "audio")]
#[tokio::test]
async fn a_call_goes_on_through_a_relay_that_refuses_its_channel() {
    let relay = LoopbackTurn::with(loopback::Options {
        refuse_channels: true,
        ..Default::default()
    });
    let client = allocation(&relay).await;
    let (da, db) = (give_devices(), give_devices());
    let (mut la, lb) = (local(126, false).await, local(127, false).await);
    la.candidates = vec![crate::calling::relays::relay_candidate(&client).unwrap()];
    la.relay = Some(client);
    la.relay_only = true;
    let offer = la.offer_sdp();
    let answer = lb.answer_sdp(&WebRtcOffer::parse(&offer).unwrap());
    let (a, _b) = call(la, lb, &offer, &answer).await;
    until("the refusal", || relay.counts().bindings_refused > 0).await;
    let before = relay.counts();
    hear_tone(&da.mic, &db.speaker).await;
    hear_tone(&db.mic, &da.speaker).await;
    let after = relay.counts();
    assert_eq!(after.bindings, 0, "{after:?}");
    assert!(after.to_peers > before.to_peers && after.to_client > before.to_client);
    assert!(a.route().await.unwrap().relayed);
}

// ---- The call's reports ----

/// A 1:1 call with abs-send-time and REMB and no transport-wide feedback:
/// what we receive is estimated and reported to the peer, whose send side
/// goes by it.
#[tokio::test]
async fn a_receive_estimate_is_reported_to_the_peer() {
    use crate::calling::abs_send_time as abs;
    let (mut la, mut lb) = (local(130, true).await, local(131, true).await);
    for l in [&mut la, &mut lb] {
        l.one_to_one = true;
        l.twcc = false;
        l.remb = true;
        l.abs_send_time_id = Some(abs::EXTENSION_ID);
    }
    let offer = la.offer_sdp_with_video();
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    lb.take_offered_twcc(&parsed);
    let answer = lb.answer_sdp_with(&parsed, true);
    la.take_answered_twcc(&WebRtcOffer::parse(&answer).unwrap());
    assert!(la.remb_on() && lb.remb_on() && !la.twcc && !lb.twcc);
    let (_a, b) = call(la, lb, &offer, &answer).await;
    let out = b.video_out.as_ref().unwrap();
    let bwe = out.bwe.as_ref().expect("an estimate from REMB alone");
    let estimate = || bwe.lock().unwrap().bps();
    let start = estimate();
    let began = std::time::Instant::now();
    let mut seq = 0u16;
    let bps = loop {
        if estimate() != start {
            break estimate();
        }
        assert!(began.elapsed() < IN_TIME, "never came: a REMB");
        seq += 1;
        let mut p = rtp::encode(PT_H264_OFFER, seq, 0, out.ssrc, &[0x41; 200]);
        let at = abs::timestamp(began.elapsed());
        assert!(abs::add_extensions(
            &mut p,
            None,
            Some((abs::EXTENSION_ID, at))
        ));
        let sealed = out.srtp.lock().await.as_mut().unwrap().protect(&p).unwrap();
        out.socket.send_to(&sealed, out.peer).await.unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
    };
    // A little video (under 200 kbit/s): the estimate is held near it,
    // below the rate B would start with.
    assert!((30_000..start).contains(&bps), "{bps} of {start}");
}

/// The network strength follows the peer's reports on our audio: nine
/// tenths of it lost makes it Bad.
#[tokio::test]
async fn heavy_loss_reported_by_the_peer_makes_the_network_strength_bad() {
    use crate::calling::network_quality::Strength;
    let (la, offer, lb, answer) = audio_pair(132).await;
    let (a, b) = call(la, lb, &offer, &answer).await;
    // The call is up: from here its timers run on tokio's own time, and
    // the peer's real reports (nothing lost) stop.
    drop(b);
    tokio::time::pause();
    tokio::time::sleep(Duration::from_secs(3)).await;
    assert_eq!(a.network_strength(), Strength::Good);
    {
        let mut s = a.stats.lock().await;
        s.packets_sent = s.packets_sent.max(200);
        s.remote_loss = Some(0.9);
    }
    tokio::time::sleep(Duration::from_secs(2)).await;
    assert_eq!(a.network_strength(), Strength::Bad);
}

// ---- What DTLS refuses ----

/// A log sink the test reads back.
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

/// The peer's end of a handshake: a UDP socket connected to ours.
struct PeerIo(std::net::UdpSocket);

impl std::io::Read for PeerIo {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        self.0.recv(buf)
    }
}

impl std::io::Write for PeerIo {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.send(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn fingerprint(cert: &X509) -> String {
    let d = cert.digest(MessageDigest::sha256()).unwrap();
    let hex: Vec<String> = d.iter().map(|b| format!("{b:02X}")).collect();
    format!("sha-256 {}", hex.join(":"))
}

/// Runs our handshake (as the `client` or the server) with an OpenSSL peer
/// that has `srtp` profiles and `cert`, against the fingerprint `expected`.
/// The keys or the refusal, and what was logged.
async fn handshake(
    client: bool,
    srtp: Option<&'static str>,
    cert: Option<(X509, PKey<Private>)>,
    expected: String,
) -> (Result<MediaKeys>, String) {
    let ours = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
    let theirs = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let to = theirs.local_addr().unwrap();
    theirs.connect(ours.local_addr().unwrap()).unwrap();
    theirs.set_read_timeout(Some(IN_TIME)).unwrap();
    let mut ctx = SslContext::builder(SslMethod::dtls()).unwrap();
    if let Some(p) = srtp {
        ctx.set_tlsext_use_srtp(p).unwrap();
    }
    if let Some((cert, key)) = &cert {
        ctx.set_certificate(cert).unwrap();
        ctx.set_private_key(key).unwrap();
    }
    ctx.set_verify(SslVerifyMode::NONE);
    let ssl = openssl::ssl::Ssl::new(&ctx.build()).unwrap();
    // (Its end of a handshake we refuse is of no interest here.)
    std::thread::spawn(move || {
        let _ = if client {
            ssl.accept(PeerIo(theirs)).is_ok()
        } else {
            ssl.connect(PeerIo(theirs)).is_ok()
        };
    });
    let (tx, rx) = std_mpsc::channel();
    let reader = tokio::spawn({
        let ours = ours.clone();
        async move {
            let mut buf = vec![0u8; 2048];
            while let Ok((n, _)) = ours.recv_from(&mut buf).await {
                if tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        }
    });
    let log = Log::default();
    let sink = log.clone();
    crate::test_support::keep_log_lines();
    let result = tokio::task::spawn_blocking(move || {
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(move || sink.clone())
            .finish();
        let id = DtlsIdentity::generate().unwrap();
        let socket = Arc::new(MediaSocket::from(ours));
        tracing::subscriber::with_default(subscriber, || {
            dtls_handshake(
                socket,
                PathFollow::fixed(to.into()),
                rx,
                &id,
                &expected,
                client,
            )
            .map(|(keys, _)| keys)
        })
    })
    .await
    .unwrap();
    reader.abort();
    let text = String::from_utf8_lossy(&log.0.lock().unwrap()).into_owned();
    (result, text)
}

/// A peer's certificate that isn't the one its SDP names gives no keys,
/// whichever side we are.
#[tokio::test]
async fn a_certificate_other_than_the_sdps_is_refused() {
    let named = DtlsIdentity::generate().unwrap().fingerprint;
    for client in [true, false] {
        let id = DtlsIdentity::generate().unwrap();
        let own = Some((id.cert.clone(), id.key.clone()));
        let (keys, _) = handshake(client, Some(SRTP_PROFILES), own.clone(), named.clone()).await;
        let e = keys.expect_err("a stranger's certificate");
        assert_eq!(
            e.to_string(),
            "DTLS certificate does not match the SDP fingerprint"
        );
        // The same peer under its own fingerprint, in any case, is taken.
        let theirs = id.fingerprint.to_lowercase();
        let (keys, _) = handshake(client, Some(SRTP_PROFILES), own, theirs).await;
        assert!(matches!(keys, Ok(MediaKeys::Aead(..))), "{keys:?}");
    }
}

/// A client that sends no certificate is refused: nothing says it's the
/// peer of the SDP.
#[tokio::test]
async fn a_peer_without_a_certificate_is_refused() {
    let named = DtlsIdentity::generate().unwrap().fingerprint;
    let (keys, _) = handshake(false, Some(SRTP_PROFILES), None, named).await;
    let e = keys.expect_err("no certificate");
    assert_eq!(e.to_string(), "Peer sent no DTLS certificate");
}

/// A peer that agrees on no SRTP profile is refused: there would be no keys
/// to seal media with.
#[tokio::test]
async fn a_peer_without_an_srtp_profile_is_refused() {
    let id = DtlsIdentity::generate().unwrap();
    let own = Some((id.cert.clone(), id.key.clone()));
    let (keys, _) = handshake(true, None, own, id.fingerprint).await;
    let e = keys.expect_err("no SRTP profile").to_string();
    assert!(e.contains("unsupported SRTP profile"), "{e}");
}

/// What was negotiated is logged for the cryptography inventory: the peer's
/// key (an RSA one here, by its size), ours and the SRTP profile.
#[tokio::test]
async fn the_log_names_both_certificates_keys_and_the_profile() {
    let key = PKey::from_rsa(openssl::rsa::Rsa::generate(2048).unwrap()).unwrap();
    let mut b = X509::builder().unwrap();
    b.set_version(2).unwrap();
    b.set_pubkey(&key).unwrap();
    b.set_not_before(&crate::test_support::cert_valid_from())
        .unwrap();
    b.set_not_after(&Asn1Time::days_from_now(2).unwrap())
        .unwrap();
    b.sign(&key, MessageDigest::sha256()).unwrap();
    let cert = b.build();
    let named = fingerprint(&cert);
    let (keys, log) = handshake(true, Some(SRTP_PROFILE), Some((cert, key)), named).await;
    assert!(matches!(keys, Ok(MediaKeys::Cm(..))), "{keys:?}");
    let line = log
        .lines()
        .find(|l| l.contains("DTLS-SRTP negotiated"))
        .unwrap_or_else(|| panic!("not logged: {log}"));
    for part in ["peer_key=RSA-2048", "local_key=secp384r1", SRTP_PROFILE] {
        assert!(line.contains(part), "{part}: {line}");
    }
}

/// The call ending during the handshake (its receive loop gone) ends the
/// handshake with an error at once, not at its time limit.
#[tokio::test]
async fn a_handshake_ends_with_the_call() {
    for client in [true, false] {
        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let to = peer.local_addr().unwrap().into();
        let (tx, rx) = std_mpsc::channel();
        drop(tx);
        let e = tokio::task::spawn_blocking(move || {
            let id = DtlsIdentity::generate().unwrap();
            let socket = Arc::new(MediaSocket::from(socket));
            dtls_handshake(socket, PathFollow::fixed(to), rx, &id, "sha-256 00", client)
                .err()
                .expect("no peer to shake hands with")
        })
        .await
        .unwrap()
        .to_string();
        assert!(e.starts_with("DTLS handshake failed: "), "{e}");
    }
}

// ---- What our answers and re-offers turn down ----

/// A meeting processor's lines we have no use for, or can't decode, are
/// turned down in their place and left out of BUNDLE: a second audio or
/// data line, one of a kind we don't know, a camera line without H.264.
#[tokio::test]
async fn a_processors_lines_we_have_no_use_for_are_turned_down() {
    let offer = crate::calling::webrtc_audio::tests::processor_move_offer();
    let map = MidMap::for_meeting_offer(&offer).unwrap();
    let ours = map.to_ours(&offer);
    let camera = line(&ours, mm::CAMERA_MID).to_string();
    let mut canonical = ours.replace(&camera, &camera.replace("H264/90000", "VP8/90000"));
    canonical.push_str(
        "m=audio 3478 RTP/AVP 0 8\r\na=mid:20\r\n\
         m=x-data 3480 RTP/AVP 127\r\na=mid:21\r\n\
         m=application 3482 UDP/BFCP *\r\na=mid:22\r\n\
         m=video 3484\r\na=mid:23\r\n",
    );
    let parsed = WebRtcOffer::parse(&canonical).unwrap();
    let mut l = local(140, true).await;
    l.meeting = true;
    let answer = l.answer_sdp_meeting(&canonical, &parsed);
    for (mid, m_line) in [
        (mm::CAMERA_MID, "m=video 0 RTP/AVP 114"),
        ("20", "m=audio 0 RTP/AVP 0"),
        ("21", "m=x-data 0 RTP/AVP 127"),
        ("22", "m=application 0 UDP/BFCP *"),
        ("23", "m=video 0 RTP/SAVP 0"),
    ] {
        let section = line(&answer, mid);
        assert_eq!(section.lines().next(), Some(m_line), "line {mid}");
        assert!(has(section, "a=inactive"), "line {mid} isn't inactive");
        assert!(
            !section.contains("a=ice-pwd:"),
            "line {mid} has a transport"
        );
        assert!(!bundle(&answer).contains(&mid), "line {mid} is in BUNDLE");
    }
    // Every line answered in the offer's order; the rest are taken.
    let mids =
        |sdp: &str| -> Vec<Option<String>> { sections(sdp).into_iter().map(|(m, _)| m).collect() };
    assert_eq!(mids(&answer), mids(&canonical));
    assert_eq!(bundle(&answer).len(), 12, "{:?}", bundle(&answer));
}

/// A re-answer keeps only lines of ours, by mid and kind, and BUNDLE names
/// what it keeps: none, no group. A line without a mid is turned down
/// without one, and an origin too short to hold a version is left as it is.
#[test]
fn a_reanswer_keeps_only_our_own_lines() {
    let ours = "v=0\r\no=- 7\r\ns=-\r\na=group:BUNDLE 0 1\r\n\
        m=audio 5000 RTP/SAVP 111\r\na=mid:0\r\na=setup:active\r\na=sendrecv\r\n\
        m=video 5000 RTP/SAVP 107\r\na=mid:1\r\na=setup:active\r\na=sendrecv\r\n";
    let offer = "v=0\r\na=group:BUNDLE 0 1\r\n\
        m=audio 9 RTP/SAVP 111\r\na=mid:0\r\na=sendonly\r\n\
        m=audio 9 RTP/SAVP 0\r\na=mid:1\r\na=sendrecv\r\n\
        m=video 9 RTP/SAVP 98\r\na=sendrecv\r\n";
    let answer = reanswer(ours, offer, 9, "passive");
    assert!(answer.contains("o=- 7\r\n"), "{answer}");
    assert_eq!(bundle(&answer), ["0"]);
    assert!(has(line(&answer, "0"), "a=recvonly"), "{answer}");
    assert!(has(line(&answer, "0"), "a=setup:passive"), "{answer}");
    // Our line 1 is video: an audio line under its mid isn't ours.
    assert!(line(&answer, "1").starts_with("m=audio 0 "), "{answer}");
    let nameless = &sections(&answer)[2];
    assert_eq!(
        (nameless.0.as_deref(), nameless.1.as_str()),
        (
            None,
            "m=video 0 RTP/SAVP 98\r\nc=IN IP4 0.0.0.0\r\na=inactive\r\n"
        )
    );
    // Nothing of ours in it.
    let none = reanswer(
        ours,
        "v=0\r\nm=text 9 RTP/SAVP 98\r\na=mid:5\r\n",
        9,
        "active",
    );
    assert!(!none.contains("a=group:BUNDLE"), "{none}");
    assert!(line(&none, "5").starts_with("m=text 0 "), "{none}");
}

/// Our offer without dial-pad tones lists no telephone-event at either
/// clock, so none is answered.
#[tokio::test]
async fn an_offer_without_tones_gets_no_tones_answered() {
    let mut l = local(142, false).await;
    assert!(l.offer_sdp().contains("telephone-event/8000"));
    l.dtmf_pt = None;
    let offer = l.offer_sdp();
    assert!(!offer.contains("telephone-event"), "{offer}");
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    assert_eq!(parsed.dtmf_for_codec(), None);
    let answer = local(143, false).await.answer_sdp(&parsed);
    assert!(!answer.contains("telephone-event"), "{answer}");
}

/// A re-offer needs the description it changes: without one it's refused
/// and nothing waits for an answer.
#[tokio::test]
async fn a_reoffer_needs_an_earlier_description() {
    let (la, lb) = (local(144, true).await, local(145, true).await);
    let offer = la.offer_sdp_with_video();
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    let answer = WebRtcOffer::parse(&lb.answer_sdp_with(&parsed, true)).unwrap();
    let (a, _b) = tokio::join!(
        WebRtcAudioSession::start_as_offerer(la, answer),
        WebRtcAudioSession::start(lb, parsed)
    );
    let a = a.unwrap();
    let e = a.reoffer(Reoffer::Camera(true)).unwrap_err();
    assert_eq!(e.to_string(), "No earlier SDP to re-offer");
    assert!(!a.reoffer_pending());
    // With it, the same change goes.
    a.set_local_sdp(&offer);
    let sent = a.reoffer(Reoffer::Camera(true)).unwrap();
    assert!(has(line(&sent, VIDEO_MID), "a=sendrecv"), "{sent}");
}

/// A call offered with a sharing line and no camera line: our screen can be
/// re-offered on it, our camera can't.
#[tokio::test]
async fn a_call_with_only_a_sharing_line_shares_but_has_no_camera() {
    let (la, lb) = (local(146, false).await, local(147, false).await);
    let full = la.offer_sdp_with_video();
    let offer = full
        .replace(line(&full, VIDEO_MID), "")
        .replace("BUNDLE 0 1 2 3", "BUNDLE 0 2 3");
    let parsed = WebRtcOffer::parse(&offer).unwrap();
    assert!(parsed.video.is_none() && parsed.sharing.is_some());
    let answer = lb.answer_sdp(&parsed);
    let (_a, b) = call(la, lb, &offer, &answer).await;
    let e = b.reoffer(Reoffer::Camera(true)).unwrap_err();
    assert_eq!(e.to_string(), "This call has no video");
    let sent = b.reoffer(Reoffer::Share(true)).unwrap();
    assert!(has(line(&sent, SHARE_MID), "a=sendonly"), "{sent}");
    let kinds = |sdp: &str| -> Vec<String> {
        let kind = |t: &str| t.split(' ').next().unwrap().to_string();
        sections(sdp).iter().map(|(_, t)| kind(t)).collect()
    };
    assert_eq!(kinds(&sent), kinds(&answer), "no line added or dropped");
}

/// Only a meeting has a media control plane: a 1:1 call whose answer
/// numbers a data line as a processor's does keeps its DTLS session for the
/// data line Teams asks for once the call is up.
#[tokio::test]
async fn a_one_to_one_call_opens_no_meetings_control_plane() {
    let (la, offer, lb, answer) = audio_pair(153).await;
    let numbered = format!(
        "{answer}m=x-data 9 RTP/SAVP 127\r\na=mid:{}\r\na=x-source-streamid:426\r\n",
        mm::DATA_MID
    );
    let parsed = WebRtcOffer::parse(&numbered).unwrap();
    assert_eq!(parsed.data_stream, Some(426));
    let (a, _b) = call(la, lb, &offer, &numbered).await;
    assert!(!a.is_meeting());
    let answer = a
        .answer_reoffer(&with_data_offer(&answer, true, 5000))
        .unwrap();
    assert!(bundle(&answer).contains(&"9"), "{answer}");
    assert!(a.send_real_time_text("hi"), "its own channel");
}

/// A 1:1 data line is answered only when its channel can run: not without
/// a transport of ours to bundle it on, not once the DTLS session is gone,
/// and a second line beside the open one stays turned down.
#[tokio::test]
async fn a_data_line_whose_channel_cant_open_is_turned_down() {
    let (la, offer, lb, answer) = audio_pair(148).await;
    let (a, b) = call(la, lb, &offer, &answer).await;
    let asked = with_data_offer(&offer, true, 4000);
    let refused = |s: &WebRtcAudioSession, offer: &str, mid: &str| {
        let answer = s.answer_reoffer(offer).unwrap();
        let down = line(&answer, mid).starts_with("m=x-data 0 ");
        (down && !bundle(&answer).contains(&mid)).then_some(())
    };
    // Our own description names no address to bundle it on.
    let without: String = answer
        .split_inclusive('\n')
        .filter(|l| !l.starts_with("c=IN IP4"))
        .collect();
    b.set_local_sdp(&without);
    refused(&b, &asked, "9").expect("no transport of ours");
    assert!(!b.send_real_time_text("hi"));
    // With it, the session is still there to open the channel in.
    b.set_local_sdp(&answer);
    assert_eq!(refused(&b, &asked, "9"), None);
    assert!(b.send_real_time_text("hi"));
    let second = asked.replace("a=mid:9", "a=mid:8").replace("0 9", "0 8");
    refused(&b, &second, "8").expect("one channel a call");
    assert!(b.send_real_time_text("still open"));

    // The DTLS session gone.
    drop(a.p2p_dtls.lock().unwrap().take());
    refused(&a, &with_data_offer(&answer, true, 5000), "9").expect("no DTLS session");
    assert!(!a.send_real_time_text("hi"));
}

/// The data line we offered opens only when the answer bundles it with the
/// call, and once: the same answer again leaves the open channel be.
#[tokio::test]
async fn our_data_line_opens_once_and_only_bundled() {
    let (la, offer, lb, answer) = audio_pair(150).await;
    let (a, b) = call(la, lb, &offer, &answer).await;
    let ours = with_data_offer(&offer, true, 4000);
    a.open_answered_data_line(&ours, &with_data_offer(&answer, false, 5000));
    assert!(!a.send_real_time_text("hi"), "a transport of its own");
    let taken = with_data_offer(&answer, true, 5000);
    a.open_answered_data_line(&ours, &taken);
    let mut peer = channel_at(&b);
    // (Our side says something of its own as the channel comes up.)
    peer.next("the channel", |_| Some(())).await;
    assert!(a.send_real_time_text("one"));
    assert_eq!(peer.hear_text("one").await, json!({ "s": "one" }));
    a.open_answered_data_line(&ours, &taken);
    assert!(a.send_real_time_text("two"));
    assert_eq!(peer.hear_text("two").await, json!({ "s": "two" }));
}
