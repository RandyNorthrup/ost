// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Teams' P2P video subscription read and written (TASK-0949).

use super::*;

fn sub(body: &str) -> Option<Message> {
    parse(body.as_bytes())
}

/// Teams' capability message (72 bytes, as OST's log saw it from Teams
/// web, 2026-12-21) and its answer, and ours.
#[test]
fn the_capability_messages_name_the_protocol() {
    let teams = br#"{"type":"p2p-capability","supportedProtocols":["video-subscription-v1"]}"#;
    assert_eq!(teams.len(), 72);
    assert_eq!(parse(teams), Some(Message::Capability { supported: true }));
    assert_eq!(
        sub(r#"{"type":"p2p-capability-ack","supportedProtocols":["video-subscription-v1"]}"#),
        Some(Message::CapabilityAck { supported: true })
    );
    // Another version only, or none: the peer doesn't speak ours.
    assert_eq!(
        sub(r#"{"type":"p2p-capability","supportedProtocols":["video-subscription-v2"]}"#),
        Some(Message::Capability { supported: false })
    );
    assert_eq!(
        sub(r#"{"type":"p2p-capability"}"#),
        Some(Message::Capability { supported: false })
    );
    assert_eq!(
        parse(&capability()),
        Some(Message::Capability { supported: true })
    );
    assert_eq!(parse(&capability()).map(|_| capability().len()), Some(72));
    assert_eq!(
        parse(&capability_ack()),
        Some(Message::CapabilityAck { supported: true })
    );
}

/// A subscription for a 960x540 tile at 30 fps (what Teams web's
/// re-offer carried, 2026-12-21), a 640x360 one, and the frame rate its
/// max-mbps leaves.
#[test]
fn a_subscription_names_the_tiles_size_and_rate() {
    let m = sub(
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":2040,"max-mbps":67500,"max-fps":3000}}"#,
    );
    assert_eq!(
        m,
        Some(Message::Subscription {
            seq: 1,
            request: Request {
                max_fs: 2040,
                max_fps: 30
            }
        })
    );
    let m = sub(r#"{"type":"p2p-video-sub","sequenceNumber":2,"fmtParams":{"max-fs":920}}"#);
    assert_eq!(
        m,
        Some(Message::Subscription {
            seq: 2,
            request: Request {
                max_fs: 920,
                max_fps: 30
            }
        })
    );
    // 15 fps asked; 11 fps left by max-mbps at 720p.
    let fps = |body: &str| match sub(body) {
        Some(Message::Subscription { request, .. }) => request.max_fps,
        other => panic!("{other:?}"),
    };
    assert_eq!(
        fps(
            r#"{"type":"p2p-video-sub","sequenceNumber":3,"fmtParams":{"max-fs":920,"max-fps":1500}}"#
        ),
        15
    );
    assert_eq!(
        fps(
            r#"{"type":"p2p-video-sub","sequenceNumber":4,"fmtParams":{"max-fs":3600,"max-mbps":40500}}"#
        ),
        11
    );
}

/// What the peer sends is checked: a missing, zero, negative, fractional
/// or absurd value, a missing sequence number, an unknown type, a long
/// message or no JSON at all is no subscription.
#[test]
fn a_bad_subscription_is_refused() {
    let bad = [
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":0}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":-920}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920.5}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":4000000000}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":"920"}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-mbps":0}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-fps":0}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-fps":99999}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-mbps":99999999999}}"#,
        r#"{"type":"p2p-video-sub","fmtParams":{"max-fs":920}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":-1,"fmtParams":{"max-fs":920}}"#,
        r#"{"type":"p2p-video-sub","sequenceNumber":1}"#,
        r#"{"type":"something-else","sequenceNumber":1,"fmtParams":{"max-fs":920}}"#,
        r#"{"sequenceNumber":1,"fmtParams":{"max-fs":920}}"#,
        r#"[1,2,3]"#,
        "not json",
    ];
    for b in bad {
        assert_eq!(sub(b), None, "{b}");
    }
    let mut long = String::from(
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920},"pad":""#,
    );
    long.push_str(&"x".repeat(MAX_LEN));
    long.push_str(r#""}"#);
    assert_eq!(sub(&long), None);
}

/// max-fps is in hundredths on the data channel, as in the SDP: Teams
/// builds both from one object (its receive capabilities' fmtpParams:
/// max-fps = getMaxFPS(), max-mbps = max-fs * max-fps / 100). The message
/// below is the p2p-video-sub Teams web (26334) sent OST for its 640x360
/// tile, word for word (live, 2026-12-22, with its profile-level-id, which
/// OST leaves alone): 30 fps. A frames-a-second 30 is refused, not read as
/// 0.3 fps; 1500 is 15.
#[test]
fn max_fps_is_in_hundredths_as_teams_sends_it() {
    let captured = r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-mbps":33750,"max-fps":3000,"profile-level-id":"64001f"}}"#;
    assert_eq!(
        sub(captured),
        Some(Message::Subscription {
            seq: 1,
            request: Request {
                max_fs: 920,
                max_fps: 30
            }
        })
    );
    assert_eq!(
        sub(
            r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":2040,"max-fps":30}}"#
        ),
        None
    );
    let Some(Message::Subscription { request, .. }) = sub(
        r#"{"type":"p2p-video-sub","sequenceNumber":1,"fmtParams":{"max-fs":920,"max-fps":1500}}"#,
    ) else {
        panic!("not read");
    };
    assert_eq!(request.max_fps, 15);
}

/// Only a newer subscription counts: one sent again or out of order is
/// ignored.
#[test]
fn stale_subscriptions_are_ignored() {
    let mut s = Subscriptions::default();
    assert!(s.accept(0));
    assert!(s.accept(1));
    assert!(!s.accept(1));
    assert!(!s.accept(0));
    assert!(s.accept(5));
    assert!(!s.accept(3));
}

/// A request moves the camera at once, then at most once an
/// [`APPLY_EVERY`]: what comes in between waits, the latest replacing the
/// one before, and goes at its turn; the one in force again needs nothing.
#[test]
fn requests_are_paced_and_the_last_one_goes() {
    let t = std::time::Instant::now();
    let ms = |n: u64| t + std::time::Duration::from_millis(n);
    let r = |fs: u32| Request {
        max_fs: fs,
        max_fps: 30,
    };
    let mut s = Subscriptions::default();
    assert_eq!(s.offer(r(99), ms(0)), Some(r(99)));
    assert_eq!(s.due(), None);
    // 100 alternating in 200 ms: none goes before its turn.
    let mut taken = 1;
    for k in 1..100u64 {
        let fs = if k % 2 == 0 { 99 } else { 3600 };
        if s.offer(r(fs), ms(2 * k)).is_some() {
            taken += 1;
        }
        if s.take_due(ms(2 * k)).is_some() {
            taken += 1;
        }
    }
    assert_eq!(taken, 1);
    assert_eq!(s.due(), Some(ms(250)));
    assert_eq!(s.take_due(ms(249)), None);
    assert_eq!(s.take_due(ms(250)), Some(r(3600)));
    assert_eq!(s.due(), None);
    // The one in force again: nothing to do, and what waited goes away.
    assert_eq!(s.offer(r(920), ms(300)), None);
    assert_eq!(s.offer(r(3600), ms(310)), None);
    assert_eq!(s.due(), None);
    // After its turn a new one goes at once.
    assert_eq!(s.offer(r(920), ms(500)), Some(r(920)));
}

/// What's logged at info: the first capability and the first ack, and a
/// taken request at most once a [`LOG_EVERY`].
#[test]
fn a_chatty_peer_is_logged_at_info_now_and_then() {
    let t = std::time::Instant::now();
    let mut s = Subscriptions::default();
    assert!(s.log_capability());
    assert!(!s.log_capability());
    assert!(s.log_ack());
    assert!(!s.log_ack());
    assert!(s.log_taken(t));
    assert!(!s.log_taken(t + std::time::Duration::from_millis(999)));
    assert!(s.log_taken(t + LOG_EVERY));
}
