// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The SDES offers and answers read back by the offer parser.

use super::*;
use crate::calling::ice::{CandidateType, IceCandidate, Transport};

fn candidate(addr: &str, port: u16, kind: CandidateType) -> IceCandidate {
    IceCandidate {
        foundation: "7".into(),
        component: 1,
        transport: Transport::Udp,
        priority: 100,
        address: addr.into(),
        port,
        candidate_type: kind,
        raddr: None,
        rport: None,
    }
}

/// The SRTP key in a crypto line parses as AES_CM_128_HMAC_SHA1_80.
fn key_parses(line: &str) {
    let m = crate::calling::srtp::parse_crypto_line(line).unwrap();
    assert_eq!(m.tag, 2);
}

#[test]
fn ice_credentials_are_hex_of_the_right_length() {
    let u = generate_ice_ufrag();
    let p = generate_ice_pwd();
    assert_eq!(u.len(), 4);
    assert_eq!(p.len(), 24);
    assert!(u.chars().chain(p.chars()).all(|c| c.is_ascii_hexdigit()));
    assert_ne!(generate_ice_pwd(), p);
    // Thirty random bytes, base64.
    assert_eq!(generate_srtp_key().len(), 40);
    assert!(get_local_ip().parse::<std::net::IpAddr>().is_ok());
}

#[test]
fn an_audio_offer_carries_our_credentials_key_and_candidates() {
    let none = generate_sdp_offer("10.1.1.1", 5000, "abcd", "p".repeat(24).as_str(), &[]);
    assert!(none.sdp.contains("m=audio 5000 RTP/SAVP 0\r\n"));
    assert!(
        none.sdp
            .contains("a=candidate:1 1 UDP 2130706431 10.1.1.1 5000 typ host\r\n")
    );
    assert!(none.sdp.contains(&none.crypto_line));
    key_parses(&none.crypto_line);
    let parsed = parse_sdp_offer(&none.sdp).unwrap();
    assert_eq!(parsed.ice_ufrag, "abcd");
    assert_eq!(parsed.ice_pwd, "p".repeat(24));
    assert_eq!(
        (parsed.candidate_ip.as_str(), parsed.candidate_port),
        ("10.1.1.1", 5000)
    );
    assert_eq!(parsed.crypto_lines, vec![none.crypto_line.clone()]);
    assert!(parsed.video.is_none());

    let cands = [
        candidate("192.0.2.5", 6000, CandidateType::Host),
        candidate("198.51.100.9", 7000, CandidateType::ServerReflexive),
    ];
    let with = generate_sdp_offer("10.1.1.1", 5000, "efgh", "q".repeat(24).as_str(), &cands);
    assert!(!with.sdp.contains("2130706431"));
    assert_eq!(with.ice_ufrag, "efgh");
    let parsed = parse_sdp_offer(&with.sdp).unwrap();
    // The first candidate is the one to send to.
    assert_eq!(
        (parsed.candidate_ip.as_str(), parsed.candidate_port),
        ("192.0.2.5", 6000)
    );
    assert!(with.sdp.contains("typ srflx"));
}

#[test]
fn an_answer_follows_the_offer_with_video_when_offered() {
    let audio_only =
        parse_sdp_offer("v=0\r\nm=audio 1 RTP/SAVP 0\r\na=ice-ufrag:aaaa\r\na=ice-pwd:bbbb\r\n")
            .unwrap();
    let a = generate_sdp_answer_full("10.0.0.2", 4000, 4002, &audio_only, &[], &[]);
    assert!(a.video_crypto_line.is_none() && a.video_ice_ufrag.is_none());
    assert!(!a.sdp.contains("m=video"));
    assert!(!a.sdp.contains("x-mediabw"));
    assert!(
        a.sdp
            .contains("a=candidate:1 1 UDP 2130706431 10.0.0.2 4000 typ host")
    );
    key_parses(&a.audio_crypto_line);

    let with_video = parse_sdp_offer(
        "v=0\r\nm=audio 1 RTP/SAVP 0\r\na=ice-ufrag:aaaa\r\na=ice-pwd:bbbb\r\n\
         m=video 2 RTP/SAVP 122\r\n",
    )
    .unwrap();
    let audio_c = [candidate("192.0.2.1", 4100, CandidateType::Host)];
    let video_c = [candidate("192.0.2.1", 4102, CandidateType::Host)];
    let a = generate_sdp_answer_full("10.0.0.2", 4000, 4002, &with_video, &audio_c, &video_c);
    assert!(a.sdp.contains("a=x-mediabw:main-video send=2000;recv=2000"));
    assert!(a.sdp.contains("m=video 4002 RTP/SAVP 122 121 123"));
    let (vu, vp) = (
        a.video_ice_ufrag.clone().unwrap(),
        a.video_ice_pwd.clone().unwrap(),
    );
    assert!(a.sdp.contains(&format!("a=ice-ufrag:{vu}")));
    assert!(a.sdp.contains(&format!("a=ice-pwd:{vp}")));
    key_parses(a.video_crypto_line.as_deref().unwrap());
    // Read back: each section its own credentials and first candidate.
    let back = parse_sdp_offer(&a.sdp).unwrap();
    assert_eq!(back.ice_ufrag, a.audio_ice_ufrag);
    assert_eq!(back.candidate_port, 4100);
    let v = back.video.unwrap();
    assert_eq!(
        (v.ice_ufrag.as_str(), v.ice_pwd.as_str()),
        (vu.as_str(), vp.as_str())
    );
    assert_eq!(v.candidate_port, 4102);
    assert_eq!(v.crypto_lines, vec![a.video_crypto_line.unwrap()]);

    // Without candidates of our own, the video line names its port.
    let a = generate_sdp_answer_full("10.0.0.2", 4000, 4002, &with_video, &[], &[]);
    assert!(
        a.sdp
            .contains("a=candidate:1 1 UDP 2130706431 10.0.0.2 4002 typ host")
    );
}

#[test]
fn audio_and_video_offers_have_a_transport_each() {
    let ac = [candidate("192.0.2.1", 5100, CandidateType::Host)];
    let vc = [candidate("192.0.2.1", 5102, CandidateType::Host)];
    let r = generate_av_sdp_offer(&AvSdpParams {
        local_ip: "10.0.0.3",
        audio_port: 5000,
        video_port: 5002,
        audio_ufrag: "au01",
        audio_pwd: "apwdapwdapwdapwdapwdapwd",
        video_ufrag: "vu01",
        video_pwd: "vpwdvpwdvpwdvpwdvpwdvpwd",
        audio_candidates: &ac,
        video_candidates: &vc,
        video_ssrc_base: 1000,
        audio_ssrc: 77,
    });
    assert!(r.sdp.contains("a=x-ssrc-range:77-77\r\n"));
    assert!(r.sdp.contains(&format!(
        "a=x-ssrc-range:1000-{}\r\n",
        1000 + crate::calling::video::VIDEO_SSRC_RANGE_SIZE - 1
    )));
    assert!(r.sdp.contains("b=CT:99980"));
    assert_ne!(r.audio_crypto_line, r.video_crypto_line);
    let back = parse_sdp_offer(&r.sdp).unwrap();
    assert_eq!(
        (back.ice_ufrag.as_str(), back.candidate_port),
        ("au01", 5100)
    );
    let v = back.video.unwrap();
    assert_eq!((v.ice_ufrag.as_str(), v.candidate_port), ("vu01", 5102));
    assert_eq!(
        (r.audio_ufrag.as_str(), r.video_pwd.as_str()),
        ("au01", "vpwdvpwdvpwdvpwdvpwdvpwd")
    );

    // The answer makes fresh credentials, and host candidates on its ports
    // when it has none.
    let a = generate_av_sdp_answer("10.0.0.4", 6000, 6002, &[], &[]);
    assert_eq!(a.audio_ufrag.len(), 4);
    assert_ne!(a.audio_ufrag, a.video_ufrag);
    assert!(
        a.sdp
            .contains("a=candidate:1 1 UDP 2130706431 10.0.0.4 6000 typ host")
    );
    assert!(
        a.sdp
            .contains("a=candidate:1 1 UDP 2130706431 10.0.0.4 6002 typ host")
    );
    key_parses(&a.audio_crypto_line);
    key_parses(&a.video_crypto_line);
}

#[test]
fn offers_take_session_credentials_and_video_falls_back_to_audios() {
    // Credentials at session level, a video line without its own, crypto
    // and candidates in other sections ignored.
    let sdp = "v=0\r\na=ice-ufrag:sess\r\na=ice-pwd:sesspwd\r\n\
               m=audio 1 RTP/SAVP 0\r\n\
               a=candidate:1 1 UDP 1 10.9.9.9 1111 typ host\r\n\
               a=candidate:2 1 UDP 1 10.9.9.8 2222 typ host\r\n\
               a=candidate:short\r\n\
               a=cryptoscale:1 client AES_CM_128_HMAC_SHA1_80 inline:x|2^31\r\n\
               m=video 2 RTP/SAVP 122\r\n\
               m=application 3 UDP/DTLS/SCTP webrtc-datachannel\r\n\
               a=ice-ufrag:appl\r\na=crypto:9 AES_CM_128_HMAC_SHA1_80 inline:y\r\n\
               a=candidate:3 1 UDP 1 10.7.7.7 3333 typ host\r\n";
    let o = parse_sdp_offer(sdp).unwrap();
    assert_eq!(
        (o.ice_ufrag.as_str(), o.ice_pwd.as_str()),
        ("sess", "sesspwd")
    );
    assert_eq!(
        (o.candidate_ip.as_str(), o.candidate_port),
        ("10.9.9.9", 1111)
    );
    assert!(o.crypto_line.starts_with("a=cryptoscale:1"));
    assert_eq!(o.crypto_lines.len(), 1);
    let v = o.video.unwrap();
    assert_eq!(
        (v.ice_ufrag.as_str(), v.ice_pwd.as_str()),
        ("sess", "sesspwd")
    );
    assert_eq!(
        (v.candidate_ip.as_str(), v.candidate_port),
        ("10.9.9.9", 1111)
    );
    assert_eq!(v.crypto_lines, o.crypto_lines);
    // No ufrag anywhere: no offer we can answer.
    let err = parse_sdp_offer("v=0\r\nm=audio 1 RTP/SAVP 0\r\n").unwrap_err();
    assert!(format!("{err}").contains("ice-ufrag"));
}
