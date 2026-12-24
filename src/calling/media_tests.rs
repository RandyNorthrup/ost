// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The media sessions' send and receive loops between local UDP sockets
//! (no audio devices: the loops get channels in place of the microphone
//! and the speaker).

use super::*;
use std::sync::mpsc;

fn material(seed: u8) -> srtp::SrtpKeyingMaterial {
    srtp::SrtpKeyingMaterial {
        master_key: std::array::from_fn(|i| seed.wrapping_add(i as u8)),
        master_salt: std::array::from_fn(|i| seed.wrapping_mul(3).wrapping_add(i as u8)),
        tag: 1,
    }
}

/// SRTP contexts for a sender with key `a` and a receiver with key `b`.
fn contexts() -> (Arc<Mutex<srtp::SrtpContext>>, Arc<Mutex<srtp::SrtpContext>>) {
    let (a, b) = (material(1), material(101));
    (
        Arc::new(Mutex::new(srtp::create_context(&a, &b).unwrap())),
        Arc::new(Mutex::new(srtp::create_context(&b, &a).unwrap())),
    )
}

/// A password for our side's checks, made up at run time (tests keep no
/// fixed keys).
fn pwd() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

async fn socket() -> Arc<UdpSocket> {
    Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap())
}

/// Waits (up to five seconds) until `done` holds for the stats.
async fn wait_for<S>(stats: &Arc<Mutex<S>>, done: impl Fn(&S) -> bool) {
    for _ in 0..250 {
        if done(&*stats.lock().await) {
            return;
        }
        time::sleep(Duration::from_millis(20)).await;
    }
    panic!("timed out waiting for media");
}

/// Waits (up to five seconds) for a decoded frame for the speaker,
/// letting the receive loop run meanwhile.
async fn next_frame(rx: &mpsc::Receiver<Vec<i16>>) -> Vec<i16> {
    for _ in 0..500 {
        if let Ok(f) = rx.try_recv() {
            return f;
        }
        time::sleep(Duration::from_millis(10)).await;
    }
    panic!("no frame for the speaker");
}

#[tokio::test]
async fn silence_goes_out_every_20_ms_and_plays_as_silence() {
    let (tx_ctx, rx_ctx) = contexts();
    let (a, b) = (socket().await, socket().await);
    let sent = Arc::new(Mutex::new(MediaStats::default()));
    let got = Arc::new(Mutex::new(MediaStats::default()));
    let (spk_tx, spk_rx) = mpsc::sync_channel(64);
    let send = tokio::spawn(send_loop(
        a.clone(),
        b.local_addr().unwrap(),
        tx_ctx,
        0x1234_5678,
        sent.clone(),
        None,
        Arc::new(AtomicBool::new(false)),
    ));
    let recv = tokio::spawn(recv_loop_with_stun(
        b,
        rx_ctx,
        got.clone(),
        pwd(),
        Some(spk_tx),
    ));
    wait_for(&got, |s| s.packets_received >= 3).await;
    send.abort();
    recv.abort();

    let s = got.lock().await;
    assert!(sent.lock().await.packets_sent >= 3);
    // Header and 160 PCMU bytes each.
    assert_eq!(s.bytes_received, s.packets_received * 172);
    // Sequence numbers and timestamps count up from 0 by 1 and 160.
    assert_eq!(u64::from(s.last_seq) + 1, s.packets_received);
    assert_eq!(s.last_timestamp, u32::from(s.last_seq) * 160);
    let frame = next_frame(&spk_rx).await;
    assert_eq!(frame.len(), 160);
    assert!(frame.iter().all(|&x| x == 0), "{frame:?}");
}

#[tokio::test]
async fn microphone_frames_are_sent_as_pcmu_padded_and_muting_sends_silence() {
    let (tx_ctx, rx_ctx) = contexts();
    let (a, b) = (socket().await, socket().await);
    let sent = Arc::new(Mutex::new(MediaStats::default()));
    let got = Arc::new(Mutex::new(MediaStats::default()));
    let (spk_tx, spk_rx) = mpsc::sync_channel(256);
    let (mic_tx, mic_rx) = mpsc::channel::<Vec<i16>>();
    let muted = Arc::new(AtomicBool::new(false));
    let send = tokio::spawn(send_loop(
        a,
        b.local_addr().unwrap(),
        tx_ctx,
        7,
        sent.clone(),
        Some(mic_rx),
        muted.clone(),
    ));
    let recv = tokio::spawn(recv_loop_with_stun(
        b,
        rx_ctx,
        got.clone(),
        pwd(),
        Some(spk_tx),
    ));
    // The first tick drops what built up before the call; then a short
    // frame (80 samples) goes out padded with silence.
    wait_for(&sent, |s| s.packets_sent >= 1).await;
    mic_tx.send(vec![1000; 80]).unwrap();
    let voiced = loop {
        let f = next_frame(&spk_rx).await;
        if f[0] != 0 {
            break f;
        }
    };
    assert_eq!(voiced.len(), 160);
    // μ-law keeps 1000 within its step size.
    assert!(
        voiced[..80].iter().all(|&x| (x - 1000).abs() < 40),
        "{voiced:?}"
    );
    assert!(voiced[80..].iter().all(|&x| x == 0), "{voiced:?}");

    // Muted: the microphone's frames are taken but silence goes out.
    muted.store(true, Ordering::Relaxed);
    for _ in 0..5 {
        mic_tx.send(vec![2000; 160]).unwrap();
    }
    let before = sent.lock().await.packets_sent;
    wait_for(&sent, |s| s.packets_sent >= before + 8).await;
    send.abort();
    // Let the last packets arrive, then look at what played.
    time::sleep(Duration::from_millis(100)).await;
    recv.abort();
    while let Ok(f) = spk_rx.try_recv() {
        assert!(
            f.iter().all(|&x| (x - 2000).abs() > 100),
            "muted audio went out"
        );
    }
}

#[tokio::test]
async fn the_receiver_counts_only_srtp_it_can_decrypt() {
    let (tx_ctx, rx_ctx) = contexts();
    let (a, b) = (socket().await, socket().await);
    let to = b.local_addr().unwrap();
    let got = Arc::new(Mutex::new(MediaStats::default()));
    // No speaker: packets are counted, nothing is played.
    let recv = tokio::spawn(recv_loop_with_stun(b, rx_ctx, got.clone(), pwd(), None));
    // STUN, junk and a packet under another key go nowhere.
    let stun = ice::build_stun_binding_request(&[1; 12]);
    a.send_to(&stun, to).await.unwrap();
    a.send_to(&[0x80, 0, 1], to).await.unwrap();
    let other = material(50);
    let mut wrong = srtp::create_context(&other, &other).unwrap();
    let pkt = srtp::protect(&mut wrong, &rtp::encode(0, 1, 160, 9, &[0xFF; 160])).unwrap();
    a.send_to(&pkt, to).await.unwrap();
    for (seq, ts) in [(40u16, 6400u32), (41, 6560)] {
        let pkt = srtp::protect(
            &mut *tx_ctx.lock().await,
            &rtp::encode(0, seq, ts, 9, &[0x7F; 20]),
        )
        .unwrap();
        a.send_to(&pkt, to).await.unwrap();
    }
    wait_for(&got, |s| s.packets_received >= 2).await;
    time::sleep(Duration::from_millis(50)).await;
    recv.abort();
    let s = got.lock().await;
    assert_eq!(s.packets_received, 2);
    assert_eq!(s.bytes_received, 2 * 32);
    assert_eq!((s.last_seq, s.last_timestamp), (41, 6560));
}

#[tokio::test]
async fn during_media_signed_checks_are_answered_and_others_ignored() {
    // Passwords made up at run time (tests keep no fixed keys).
    let (pwd, wrong_pwd) = (
        uuid::Uuid::new_v4().simple().to_string(),
        uuid::Uuid::new_v4().simple().to_string(),
    );
    let (tx_ctx, rx_ctx) = contexts();
    let (peer, b) = (socket().await, socket().await);
    let to = b.local_addr().unwrap();
    let got = Arc::new(Mutex::new(MediaStats::default()));
    let (spk_tx, spk_rx) = mpsc::sync_channel(8);
    let recv = tokio::spawn(recv_loop_with_stun(
        b,
        rx_ctx,
        got.clone(),
        pwd.clone(),
        Some(spk_tx),
    ));
    let mut buf = [0u8; 1500];

    // An unsigned check and a stray response get no answer.
    peer.send_to(&ice::build_stun_binding_request(&[2; 12]), to)
        .await
        .unwrap();
    let stray = ice::build_binding_response(&[3; 12], to, None);
    peer.send_to(&stray, to).await.unwrap();
    // A check signed with the wrong password gets none either.
    let wrong = ice::build_ice_binding_request(&[4; 12], "a:b", wrong_pwd.as_bytes(), 1, true, 1);
    peer.send_to(&wrong, to).await.unwrap();
    // A check signed with our password is answered, to its sender, naming
    // it, signed with our password.
    let txn = [5u8; 12];
    let check = ice::build_ice_binding_request(&txn, "a:b", pwd.as_bytes(), 1, true, 1);
    peer.send_to(&check, to).await.unwrap();
    let (n, from) = time::timeout(Duration::from_secs(5), peer.recv_from(&mut buf))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(from, to);
    let resp = &buf[..n];
    assert!(ice::is_stun_response(resp));
    assert_eq!(ice::get_transaction_id(resp), Some(txn));
    assert_eq!(
        ice::parse_binding_response(resp),
        Some(peer.local_addr().unwrap())
    );
    assert!(ice::verify_message_integrity(resp, pwd.as_bytes()));
    // Only that one answer came.
    assert!(
        time::timeout(Duration::from_millis(100), peer.recv_from(&mut buf))
            .await
            .is_err()
    );

    // Media still plays, and junk doesn't count.
    peer.send_to(&[0x80; 40], to).await.unwrap();
    let pkt = srtp::protect(
        &mut *tx_ctx.lock().await,
        &rtp::encode(0, 3, 480, 9, &[0xFF; 160]),
    )
    .unwrap();
    peer.send_to(&pkt, to).await.unwrap();
    assert_eq!(next_frame(&spk_rx).await.len(), 160);
    recv.abort();
    let s = got.lock().await;
    assert_eq!(
        (s.packets_received, s.last_seq, s.last_timestamp),
        (1, 3, 480)
    );
}

#[tokio::test]
async fn video_sessions_send_black_keyframes_the_other_side_reassembles() {
    let mat_a = srtp::SdesKeys::Cm(material(7));
    let mat_b = srtp::SdesKeys::Cm(material(77));
    // B first, sending to a socket nobody reads; then A, sending to B.
    let sink = socket().await;
    let b_socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let b_addr = b_socket.local_addr().unwrap();
    let mut b = VideoMediaSession::start_on(b_socket, sink.local_addr().unwrap(), &mat_b, &mat_a)
        .await
        .unwrap();
    let a_socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let mut a = VideoMediaSession::start_on(a_socket, b_addr, &mat_a, &mat_b)
        .await
        .unwrap();
    wait_for(&b.stats, |s| s.frames_received >= 2).await;
    a.stop().await;
    b.stop().await;
    let (sa, sb) = (a.stats().await, b.stats().await);
    assert!(sa.frames_sent >= 2);
    // Each black keyframe is five packets: PACSI, SPS, PPS, the prefix
    // and the IDR slice.
    assert!(sa.packets_sent >= 5 * sa.frames_sent, "{sa:?}");
    assert!(sb.packets_received >= 5);
    assert!(sb.bytes_received > 0);
    // B sent its own keyframes to the socket nobody reads.
    assert!(sb.packets_sent > 0);
}

#[tokio::test]
async fn the_video_receiver_skips_stun_and_what_it_cannot_decrypt() {
    let (tx_ctx, rx_ctx) = contexts();
    let (a, b) = (socket().await, socket().await);
    let to = b.local_addr().unwrap();
    let got = Arc::new(Mutex::new(VideoStats::default()));
    let recv = tokio::spawn(video_recv_loop(b, rx_ctx, got.clone()));
    a.send_to(&ice::build_stun_binding_request(&[1; 12]), to)
        .await
        .unwrap();
    a.send_to(&[0x80; 30], to).await.unwrap();
    // A frame of the black keyframe, then an RTP packet with an empty
    // payload (a depacketizer error, still a received packet).
    let mut packetizer = video::VideoPacketizer::new(42);
    let packets = packetizer.packetize_frame(&video::generate_black_iframe());
    let mut local = video::VideoDepacketizer::new();
    for p in &packets {
        let d = rtp::decode(p).unwrap();
        let _ = local.depacketize(&d.payload, d.marker);
        let s = srtp::protect(&mut *tx_ctx.lock().await, p).unwrap();
        a.send_to(&s, to).await.unwrap();
    }
    let empty = srtp::protect(
        &mut *tx_ctx.lock().await,
        &rtp::encode(video::PT_H264, 500, 0, 42, &[]),
    )
    .unwrap();
    a.send_to(&empty, to).await.unwrap();
    let n = packets.len() as u64 + 1;
    wait_for(&got, |s| s.packets_received >= n).await;
    time::sleep(Duration::from_millis(50)).await;
    recv.abort();
    let s = got.lock().await;
    assert_eq!(s.packets_received, n);
    assert_eq!(s.frames_received, local.frames_received);
    assert!(s.frames_received >= 1);
}
