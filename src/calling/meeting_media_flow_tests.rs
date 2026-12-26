// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The media control plane session against a scripted media processor (or
//! a 1:1 peer): what it asks for, and what it passes on from the channel.

use super::*;
use crate::calling::datapacket;
use crate::calling::mcp::{
    self, Header, PROCESSOR_ID, RTT_DATA_ID, SIGN_LANGUAGE_DATA_ID, TRANSCRIPT_DATA_ID,
};
use crate::event_hub::Event;
use serde_json::{Value, json};

/// A layer request the session passed on: the stream and its layers.
type Layers = (i64, Vec<String>);

const ME: u32 = 7701;
const OTHER: u32 = 7702;

fn slot(mid: &str, msid: i64) -> Slot {
    Slot {
        mid: mid.into(),
        stream_msid: msid,
        ssrcs: (0, 0),
        pt: 107,
    }
}

/// The MCP messages among `packets`.
fn messages(packets: &[Vec<u8>]) -> Vec<Value> {
    packets
        .iter()
        .filter_map(|p| mcp::decode(p))
        .flat_map(|(_, m)| m)
        .collect()
}

/// Everything sent so far, gathered until `want` holds of it (or 5 s).
async fn sent_until(
    out: &std::sync::mpsc::Receiver<Vec<u8>>,
    seen: &mut Vec<Vec<u8>>,
    what: &str,
    want: impl Fn(&[Vec<u8>]) -> bool,
) {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        while let Ok(p) = out.try_recv() {
            seen.push(p);
        }
        if want(seen) {
            return;
        }
        assert!(std::time::Instant::now() < deadline, "never sent: {what}");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// The body of the first hub event at `path` that `want` accepts.
async fn event_at(
    hub: &mut tokio::sync::broadcast::Receiver<Event>,
    path: &str,
    want: impl Fn(&Value) -> bool,
) -> Value {
    whole_event_at(hub, path, want).await["body"].clone()
}

/// As [`event_at`], with what stands beside the body.
async fn whole_event_at(
    hub: &mut tokio::sync::broadcast::Receiver<Event>,
    path: &str,
    want: impl Fn(&Value) -> bool,
) -> Value {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(5);
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        let e = match tokio::time::timeout(left, hub.recv()).await {
            Ok(Ok(e)) => e,
            Ok(Err(_)) => continue,
            Err(_) => panic!("no {path} event"),
        };
        let Ok(v) = serde_json::from_str::<Value>(&e.json) else {
            continue;
        };
        if v["callAgentPath"] == path && want(&v["body"]) {
            return v;
        }
    }
}

/// Whether an event at one of `paths` from `source` comes within a short
/// while.
async fn any_event_from(
    hub: &mut tokio::sync::broadcast::Receiver<Event>,
    paths: &[&str],
    source: u32,
) -> bool {
    let deadline = tokio::time::Instant::now() + Duration::from_millis(300);
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        match tokio::time::timeout(left, hub.recv()).await {
            Ok(Ok(e)) => {
                let v: Value = serde_json::from_str(&e.json).unwrap_or_default();
                if paths.iter().any(|p| v["callAgentPath"] == *p) && v["body"]["sourceId"] == source
                {
                    return true;
                }
            }
            Ok(Err(_)) => {}
            Err(_) => return false,
        }
    }
}

fn from_processor(message: Value) -> DataEvent {
    DataEvent::Message(mcp::encode(
        Header {
            seq: 1,
            from: PROCESSOR_ID,
            to: ME as i32,
        },
        &message,
    ))
}

fn from_other(data_id: u8, payload: Value) -> DataEvent {
    DataEvent::Message(datapacket::packetize(
        data_id,
        0,
        OTHER,
        &[ME],
        payload.to_string().as_bytes(),
    ))
}

#[tokio::test]
async fn a_meeting_session_asks_for_its_sources_and_passes_on_what_comes() {
    let mut hub = crate::event_hub::subscribe();
    let (tx, out) = std::sync::mpsc::channel();
    let (events, erx) = tokio::sync::mpsc::unbounded_channel();
    let layers: Arc<Mutex<Vec<Layers>>> = Arc::default();
    let got_layers = layers.clone();
    let v = MeetingVideo::start(
        vec![slot("3", 100), slot("4", 101)],
        Some(slot("11", 200)),
        DataSender::for_test(tx),
        erx,
        Box::new(move |stream, l| lock(&got_layers).push((stream, l.to_vec()))),
    );
    let mut seen = Vec::new();

    // Before the session is up, nothing of ours goes.
    v.send_real_time_text("early");
    v.send_sign_language(true, 100);
    events.send(DataEvent::Open).unwrap();
    sent_until(&out, &mut seen, "syn", |s| {
        messages(s).iter().any(|m| m["type"] == "syn")
    })
    .await;
    assert!(
        !seen
            .iter()
            .any(|p| datapacket::data_id(p) == Some(RTT_DATA_ID)),
        "real-time text before the session"
    );
    assert_eq!(v.source_id(), None);

    // The processor names us; we ask for what's shown.
    let shown = v.show(&[(55, 1280), (56, 150)]);
    assert_eq!(shown.len(), 2);
    events
        .send(from_processor(json!({ "type": "ack" })))
        .unwrap();
    sent_until(&out, &mut seen, "source requests", |s| {
        let sr: Vec<Value> = messages(s)
            .into_iter()
            .filter(|m| m["type"] == "sr")
            .collect();
        sr.len() >= 2
    })
    .await;
    assert_eq!(v.source_id(), Some(ME));
    let sr: Vec<Value> = messages(&seen)
        .into_iter()
        .filter(|m| m["type"] == "sr")
        .collect();
    let info = |src: i64| {
        sr.iter()
            .map(|m| &m["controlVideoStreaming"]["controlInfo"])
            .find(|c| c["sourceId"] == src)
            .cloned()
            .unwrap_or_else(|| panic!("no request for {src}: {sr:?}"))
    };
    // A large tile up to 1080p, a small one 320x180.
    assert_eq!(info(55)["fmtParams"][0]["max-fs"], 8160);
    assert_eq!(info(56)["fmtParams"][0]["max-fs"], 240);

    // A presenter's screen on the sharing line.
    v.show_share(Some(77));
    sent_until(&out, &mut seen, "share request", |s| {
        messages(s).iter().any(|m| {
            m["type"] == "sr" && m["controlVideoStreaming"]["controlInfo"]["sourceId"] == 77
        })
    })
    .await;
    let share = messages(&seen)
        .into_iter()
        .find(|m| m["controlVideoStreaming"]["controlInfo"]["sourceId"] == 77)
        .unwrap();
    assert_eq!(
        share["controlVideoStreaming"]["controlInfo"]["streamMsid"],
        200
    );
    // New stream ids for the slots: asked again on them.
    v.update_slots(vec![slot("3", 300), slot("4", 301)], None);
    sent_until(&out, &mut seen, "requests on new streams", |s| {
        messages(s).iter().any(|m| {
            m["type"] == "sr" && m["controlVideoStreaming"]["controlInfo"]["streamMsid"] == 300
        })
    })
    .await;
    // The same slots again change nothing; no slots are ignored.
    v.update_slots(vec![slot("3", 300), slot("4", 301)], None);
    v.update_slots(Vec::new(), None);

    // The heartbeat, once a second.
    sent_until(&out, &mut seen, "heartbeat", |s| {
        messages(s).iter().any(|m| m["type"] == "heartbeat")
    })
    .await;

    // Now ours goes: real-time text and sign language.
    v.send_real_time_text("hi");
    v.send_sign_language(true, 1500);
    sent_until(&out, &mut seen, "rtt and sign language", |s| {
        s.iter()
            .any(|p| datapacket::data_id(p) == Some(RTT_DATA_ID))
            && s.iter()
                .any(|p| datapacket::data_id(p) == Some(SIGN_LANGUAGE_DATA_ID))
    })
    .await;

    // What the processor tells us.
    events
        .send(from_processor(
            json!({ "type": "vdclc", "sourceId": 9001, "fmtParamsList": ["a", "b"] }),
        ))
        .unwrap();
    events
        .send(from_processor(
            json!({ "type": "dsh", "dominantSpeakerHistory": [7702, 55] }),
        ))
        .unwrap();
    for m in [
        json!({ "type": "bwe", "bw": 1_234_567, "video_bw": 1000 }),
        json!({ "type": "sr_res", "sequenceNumber": 1, "result": "ok" }),
        json!({ "type": "heartbeat" }),
        json!({ "type": "something-new" }),
    ] {
        events.send(from_processor(m)).unwrap();
    }
    let speakers = event_at(&mut hub, "ost/dominantSpeakers/", |b| {
        b["sourceIds"] == json!([7702, 55])
    })
    .await;
    assert_eq!(speakers["sourceIds"][0], 7702);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while lock(&layers).is_empty() {
        assert!(std::time::Instant::now() < deadline, "no layer request");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(
        lock(&layers)[0],
        (9001, vec!["a".to_string(), "b".to_string()])
    );

    // Others' words: captions, real-time text, signing.
    events
        .send(from_other(
            TRANSCRIPT_DATA_ID,
            json!({ "recognitionResults": [{ "text": "Hello 7702" }] }),
        ))
        .unwrap();
    events
        .send(from_other(RTT_DATA_ID, json!({ "s": "typed" })))
        .unwrap();
    events
        .send(from_other(
            SIGN_LANGUAGE_DATA_ID,
            json!({ "signDetected": true }),
        ))
        .unwrap();
    let transcript = whole_event_at(&mut hub, "ost/transcript/", |b| {
        b["recognitionResults"][0]["text"] == "Hello 7702"
    })
    .await;
    assert_eq!(transcript["peer"], false, "a processor's words");
    let rtt = event_at(&mut hub, "ost/rtt/", |b| b["sourceId"] == OTHER).await;
    assert_eq!(rtt["s"], "typed");
    let sign = event_at(&mut hub, "ost/signLanguage/", |b| b["sourceId"] == OTHER).await;
    assert_eq!(sign["signDetected"], true);

    // On hold, the call shown doesn't get them.
    v.set_held(true);
    events
        .send(from_other(RTT_DATA_ID, json!({ "s": "while held" })))
        .unwrap();
    events
        .send(from_other(
            SIGN_LANGUAGE_DATA_ID,
            json!({ "signDetected": false }),
        ))
        .unwrap();
    assert!(!any_event_from(&mut hub, &["ost/rtt/", "ost/signLanguage/"], OTHER).await);
    v.set_held(false);
    events
        .send(from_other(RTT_DATA_ID, json!({ "s": "back" })))
        .unwrap();
    let rtt = event_at(&mut hub, "ost/rtt/", |b| b["sourceId"] == OTHER).await;
    assert_eq!(rtt["s"], "back");

    // A cleared share frees the sharing line (SOURCE_NONE).
    v.show_share(None);
    sent_until(&out, &mut seen, "share released", |s| {
        messages(s).iter().any(|m| {
            m["type"] == "sr"
                && m["controlVideoStreaming"]["controlInfo"]["streamMsid"] == 200
                && m["controlVideoStreaming"]["controlInfo"]["sourceId"] == -1
        })
    })
    .await;

    events.send(DataEvent::Closed).unwrap();
}

#[tokio::test]
async fn a_one_to_one_peer_is_up_at_once_with_no_processor() {
    let mut hub = crate::event_hub::subscribe();
    let (tx, out) = std::sync::mpsc::channel();
    let (events, erx) = tokio::sync::mpsc::unbounded_channel();
    let v = MeetingVideo::start_peer(DataSender::for_test(tx), erx, ME, OTHER, Box::new(|_| {}));
    events.send(DataEvent::Open).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while v.source_id().is_none() {
        assert!(std::time::Instant::now() < deadline, "never up");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(v.source_id(), Some(UNKNOWN_SOURCE));

    // Teams sends as the unknown source.
    let rtt = datapacket::packetize(
        RTT_DATA_ID,
        0,
        UNKNOWN_SOURCE,
        &[UNKNOWN_SOURCE],
        json!({ "s": "peer words" }).to_string().as_bytes(),
    );
    events.send(DataEvent::Message(rtt)).unwrap();
    let got = event_at(&mut hub, "ost/rtt/", |b| b["s"] == "peer words").await;
    assert_eq!(got["sourceId"], UNKNOWN_SOURCE);
    // Speech results say that no processor sent them.
    let speech = datapacket::packetize(
        TRANSCRIPT_DATA_ID,
        0,
        UNKNOWN_SOURCE,
        &[UNKNOWN_SOURCE],
        json!({ "recognitionResults": [{ "text": "Hello 7703" }] })
            .to_string()
            .as_bytes(),
    );
    events.send(DataEvent::Message(speech)).unwrap();
    let got = whole_event_at(&mut hub, "ost/transcript/", |b| {
        b["recognitionResults"][0]["text"] == "Hello 7703"
    })
    .await;
    assert_eq!(got["peer"], true);
    // Input from someone not in control is dropped.
    let input = datapacket::packetize(
        crate::calling::screen_control::INPUT_DATA_ID,
        0,
        UNKNOWN_SOURCE,
        &[UNKNOWN_SOURCE],
        &[0, 1, 65],
    );
    events.send(DataEvent::Message(input)).unwrap();

    // Ours goes at once, and no syn or heartbeat.
    v.send_real_time_text("x");
    let mut seen = Vec::new();
    sent_until(&out, &mut seen, "peer rtt", |s| {
        s.iter()
            .any(|p| datapacket::data_id(p) == Some(RTT_DATA_ID))
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1200)).await;
    while let Ok(p) = out.try_recv() {
        seen.push(p);
    }
    let types: Vec<Value> = messages(&seen)
        .into_iter()
        .map(|m| m["type"].clone())
        .collect();
    assert!(!types.contains(&json!("syn")), "{types:?}");
    assert!(!types.contains(&json!("heartbeat")), "{types:?}");
    drop(events);
}

/// The P2P video subscription bodies among `packets` (data id 32).
fn subscription_bodies(packets: &[Vec<u8>]) -> Vec<Value> {
    packets
        .iter()
        .filter(|p| datapacket::data_id(p) == Some(crate::calling::p2p_video_sub::DATA_ID))
        .filter_map(|p| datapacket::Depacketizer::new().push(p))
        .filter_map(|m| serde_json::from_slice(&m.payload).ok())
        .collect()
}

/// Teams' P2P video subscription on a 1:1 channel (TASK-0949): ours goes
/// as the channel opens, the peer's capability is answered, and each newer,
/// checked subscription of the peer's reaches the camera; one repeated, out
/// of order or with a zero size doesn't. A meeting's processor session
/// takes none.
#[tokio::test]
async fn a_one_to_one_peers_video_subscription_reaches_the_camera() {
    use crate::calling::p2p_video_sub::{DATA_ID, Request};
    let (tx, out) = std::sync::mpsc::channel();
    let (events, erx) = tokio::sync::mpsc::unbounded_channel();
    let (got_tx, got) = std::sync::mpsc::channel::<Option<Request>>();
    let got_tx = std::sync::Mutex::new(got_tx);
    let _v = MeetingVideo::start_peer(
        DataSender::for_test(tx),
        erx,
        ME,
        OTHER,
        Box::new(move |r| {
            let _ = got_tx.lock().unwrap().send(r);
        }),
    );
    events.send(DataEvent::Open).unwrap();
    let mut seen = Vec::new();
    sent_until(&out, &mut seen, "our capability", |s| {
        subscription_bodies(s).iter().any(|m| {
            m["type"] == "p2p-capability" && m["supportedProtocols"][0] == "video-subscription-v1"
        })
    })
    .await;
    // The peer's data packets, numbered as a sender numbers them.
    let seq = std::cell::Cell::new(0u16);
    let peer = |body: Value| {
        seq.set(seq.get() + 1);
        datapacket::packetize(
            DATA_ID,
            seq.get(),
            UNKNOWN_SOURCE,
            &[],
            body.to_string().as_bytes(),
        )
    };
    events
        .send(DataEvent::Message(peer(
            json!({"type": "p2p-capability", "supportedProtocols": ["video-subscription-v1"]}),
        )))
        .unwrap();
    sent_until(&out, &mut seen, "our ack", |s| {
        subscription_bodies(s)
            .iter()
            .any(|m| m["type"] == "p2p-capability-ack")
    })
    .await;
    let sub = |seq: u64, fs: u64| {
        peer(
            json!({"type": "p2p-video-sub", "sequenceNumber": seq, "fmtParams": {"max-fs": fs, "max-mbps": fs * 30, "max-fps": 3000}}),
        )
    };
    for p in [
        sub(1, 920),
        sub(1, 3600),
        sub(0, 3600),
        sub(2, 0),
        sub(3, 2040),
    ] {
        events.send(DataEvent::Message(p)).unwrap();
    }
    // (Polled: a blocking wait would stop the session's task on this
    // runtime's one thread.)
    let take = || async {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            if let Ok(r) = got.try_recv() {
                return r;
            }
            assert!(std::time::Instant::now() < deadline, "no subscription");
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    // The channel up: nothing from before holds.
    assert_eq!(take().await, None);
    assert_eq!(
        take().await,
        Some(Request {
            max_fs: 920,
            max_fps: 30
        })
    );
    assert_eq!(
        take().await,
        Some(Request {
            max_fs: 2040,
            max_fps: 30
        })
    );
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(got.try_recv().is_err(), "only the two newer, valid ones");
    drop(events);

    // A meeting's session (a media processor) takes none.
    let (tx, out) = std::sync::mpsc::channel();
    let (events, erx) = tokio::sync::mpsc::unbounded_channel();
    let layers: std::sync::Arc<std::sync::Mutex<Vec<Layers>>> = Default::default();
    let l = layers.clone();
    let _m = MeetingVideo::start(
        vec![slot("2", 416)],
        None,
        DataSender::for_test(tx),
        erx,
        Box::new(move |stream, ls| l.lock().unwrap().push((stream, ls.to_vec()))),
    );
    events.send(DataEvent::Open).unwrap();
    events.send(DataEvent::Message(sub(1, 920))).unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let sent: Vec<Vec<u8>> = out.try_iter().collect();
    assert!(
        subscription_bodies(&sent).is_empty(),
        "no capability in a meeting"
    );
    assert!(layers.lock().unwrap().is_empty());
    drop(events);
}

/// A 1:1 peer session for the subscription tests: what the handler is given
/// comes out of the receiver, and the channel is up.
fn subscribed_peer() -> (
    MeetingVideo,
    tokio::sync::mpsc::UnboundedSender<DataEvent>,
    std::sync::mpsc::Receiver<Option<crate::calling::p2p_video_sub::Request>>,
) {
    let (tx, _out) = std::sync::mpsc::channel();
    let (events, erx) = tokio::sync::mpsc::unbounded_channel();
    let (got_tx, got) = std::sync::mpsc::channel();
    let got_tx = std::sync::Mutex::new(got_tx);
    let v = MeetingVideo::start_peer(
        DataSender::for_test(tx),
        erx,
        ME,
        OTHER,
        Box::new(move |r| {
            let _ = got_tx.lock().unwrap().send(r);
        }),
    );
    events.send(DataEvent::Open).unwrap();
    (v, events, got)
}

/// The peer's subscription `seq` for a `fs`-macroblock tile at 30 fps, as
/// data packet `n`.
fn peer_subscription(n: u16, seq: u64, fs: u64) -> DataEvent {
    DataEvent::Message(datapacket::packetize(
        crate::calling::p2p_video_sub::DATA_ID,
        n,
        UNKNOWN_SOURCE,
        &[],
        json!({"type": "p2p-video-sub", "sequenceNumber": seq, "fmtParams": {"max-fs": fs, "max-mbps": fs * 30, "max-fps": 3000}})
            .to_string()
            .as_bytes(),
    ))
}

/// What the handler is given next (polled: a blocking wait would stop the
/// session's task on this runtime's one thread).
async fn next_given(
    got: &std::sync::mpsc::Receiver<Option<crate::calling::p2p_video_sub::Request>>,
) -> Option<crate::calling::p2p_video_sub::Request> {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(r) = got.try_recv() {
            return r;
        }
        assert!(std::time::Instant::now() < deadline, "nothing given");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// A peer's subscription goes with its channel: a small tile's limit is
/// released when the channel closes, so the camera is back at what the
/// call negotiated (the Teams fallback's re-offer isn't held to it).
#[tokio::test]
async fn a_peers_subscription_goes_with_its_channel() {
    use crate::calling::p2p_video_sub::Request;
    let (_v, events, got) = subscribed_peer();
    assert_eq!(next_given(&got).await, None);
    events.send(peer_subscription(1, 1, 99)).unwrap();
    assert_eq!(
        next_given(&got).await,
        Some(Request {
            max_fs: 99,
            max_fps: 30
        })
    );
    events.send(DataEvent::Closed).unwrap();
    assert_eq!(next_given(&got).await, None);
}

/// A channel up again starts the peer's numbering again: what the last one
/// asked is released, and its subscription 1 counts though 5 came before.
#[tokio::test]
async fn a_channel_up_again_takes_the_peers_numbering_from_the_start() {
    use crate::calling::p2p_video_sub::Request;
    let (_v, events, got) = subscribed_peer();
    assert_eq!(next_given(&got).await, None);
    events.send(peer_subscription(1, 5, 920)).unwrap();
    assert_eq!(
        next_given(&got).await,
        Some(Request {
            max_fs: 920,
            max_fps: 30
        })
    );
    events.send(DataEvent::Open).unwrap();
    assert_eq!(next_given(&got).await, None);
    events.send(peer_subscription(2, 1, 2040)).unwrap();
    assert_eq!(
        next_given(&got).await,
        Some(Request {
            max_fs: 2040,
            max_fps: 30
        })
    );
}

/// A peer alternating 99 and 3600 macroblocks every 2 ms for 200 ms (a
/// dragged window, or a peer doing it on purpose) moves our camera at most
/// four times a second, and its last request is the one in force.
#[tokio::test]
async fn a_peers_burst_of_subscriptions_is_paced_and_its_last_holds() {
    use crate::calling::p2p_video_sub::Request;
    let (_v, events, got) = subscribed_peer();
    assert_eq!(next_given(&got).await, None);
    let start = std::time::Instant::now();
    // All at once, well inside one turn: the last can only come by the
    // pacing's own wake-up, not as a request that arrives after a turn.
    for k in 0..100u16 {
        let fs = if k % 2 == 0 { 99 } else { 3600 };
        events
            .send(peer_subscription(k + 1, u64::from(k) + 1, fs))
            .unwrap();
    }
    // Past the last one's turn.
    tokio::time::sleep(Duration::from_millis(600)).await;
    let elapsed = start.elapsed();
    let given: Vec<_> = std::iter::from_fn(|| got.try_recv().ok()).collect();
    assert!(given.iter().all(Option::is_some), "{given:?}");
    let most = 1 + elapsed.as_millis() / 250;
    assert!(
        (given.len() as u128) <= most,
        "{} taken in {elapsed:?}: {given:?}",
        given.len()
    );
    assert_eq!(
        given.last(),
        Some(&Some(Request {
            max_fs: 3600,
            max_fps: 30
        }))
    );
}
