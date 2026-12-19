// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More of MUCHv2 mixing: lost packets concealed by each speaker's own
//! decoder (capped as Teams caps them), and packets OST can't use.

use super::*;

#[cfg(feature = "audio")]
fn tone(f: f32, n: usize) -> Vec<i16> {
    (0..960)
        .map(|i| {
            (((n * 960 + i) as f32 * 2.0 * std::f32::consts::PI * f / 48000.0).sin() * 8000.0)
                as i16
        })
        .collect()
}

fn packet(kind: u8, src: u32, frame: &[u8]) -> Vec<u8> {
    let mut p = vec![1u8, kind];
    p.extend(src.to_be_bytes());
    p.extend((frame.len() as u16).to_be_bytes());
    p.extend(frame);
    p
}

/// One packet with each of `streams` (kind, source, frame).
#[cfg(feature = "audio")]
fn packet_of(streams: &[(u8, u32, &[u8])]) -> Vec<u8> {
    let mut p = vec![streams.len() as u8];
    for (kind, src, frame) in streams {
        p.push(*kind);
        p.extend(src.to_be_bytes());
        p.extend((frame.len() as u16).to_be_bytes());
        p.extend(*frame);
    }
    p
}

/// Packets lost before one that came: each speaker already talking is
/// concealed by their own decoder, at their own place (speaker 1 left,
/// speaker 2 right); at most five packets' worth; a speaker not yet heard
/// isn't made up.
#[cfg(feature = "audio")]
#[test]
fn lost_packets_are_concealed_per_speaker() {
    let mut encoders: Vec<opus::Encoder> = (0..2)
        .map(|_| opus::Encoder::new(48_000, opus::Channels::Mono, opus::Application::Voip).unwrap())
        .collect();
    let mut encode = |who: usize, f: f32, n: usize| {
        let mut frame = vec![0u8; 400];
        let len = encoders[who].encode(&tone(f, n), &mut frame).unwrap();
        frame.truncate(len);
        frame
    };
    let mut m = MuchMixer::new(48_000);
    let place = |s: u32| Some(if s == 1 { -1.0 } else { 1.0 });
    for n in 0..5 {
        let (a, b) = (encode(0, 440.0, n), encode(1, 660.0, n));
        let both = packet_of(&[(KIND_OPUS, 1, &a), (KIND_OPUS, 2, &b)]);
        assert_eq!(m.decode(&both, &place).len(), 960);
    }
    let energy =
        |out: &[[i16; 2]], c: usize| out.iter().map(|x| f64::from(x[c]).powi(2)).sum::<f64>();
    // Only speaker 2 in the packet after the gap: concealed on the right.
    let b = encode(1, 660.0, 7);
    let right = m.conceal(&packet_of(&[(KIND_OPUS, 2, &b)]), 2, &place);
    assert_eq!(right.len(), 2 * 960, "two packets' worth");
    assert!(
        energy(&right, 1) > 4.0 * energy(&right, 0),
        "speaker 2 on the right"
    );
    // Only speaker 1: on the left.
    let a = encode(0, 440.0, 7);
    let left = m.conceal(&packet_of(&[(KIND_OPUS, 1, &a)]), 2, &place);
    assert!(
        energy(&left, 0) > 4.0 * energy(&left, 1),
        "speaker 1 on the left"
    );
    // Both: each concealed with their own decoder and mixed.
    let (a, b) = (encode(0, 440.0, 9), encode(1, 660.0, 9));
    let both = m.conceal(
        &packet_of(&[(KIND_OPUS, 1, &a), (KIND_OPUS, 2, &b)]),
        1,
        &place,
    );
    assert_eq!(both.len(), 960);
    assert!(
        energy(&both, 0) > 0.0 && energy(&both, 1) > 0.0,
        "both sides heard"
    );
    // A long gap is concealed for five packets at most.
    assert_eq!(
        m.conceal(&packet_of(&[(KIND_OPUS, 1, &a)]), 9, &place)
            .len(),
        5 * 960
    );
    // Nobody heard yet, or nothing that parses: nothing made up.
    let c = encode(0, 440.0, 10);
    assert!(
        m.conceal(&packet_of(&[(KIND_OPUS, 9, &c)]), 2, &place)
            .is_empty()
    );
    assert!(m.conceal(&[3, 1, 2], 2, &place).is_empty());
}

/// A stream kind OST doesn't decode, or a packet that doesn't parse,
/// gives no audio and keeps no decoder.
#[test]
fn packets_ost_cant_use_give_nothing() {
    let mut m = MuchMixer::new(48_000);
    let centre = |_: u32| None;
    assert!(m.decode(&packet(0x99, 5, &[1, 2, 3]), &centre).is_empty());
    assert!(m.decode(&packet(0x99, 6, &[1, 2, 3]), &centre).is_empty());
    assert!(m.decode(&[2, 0x44], &centre).is_empty());
    assert!(m.speakers().is_empty());
}
