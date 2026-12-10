//! More of MUCHv2 mixing: lost packets concealed by each speaker's own
//! decoder (capped as Teams caps them), and packets OST can't use.

use super::*;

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

/// Packets lost before one that came: each speaker already talking is
/// concealed by their own decoder, on their side; at most five packets'
/// worth; a speaker not yet heard isn't made up.
#[cfg(feature = "audio")]
#[test]
fn lost_packets_are_concealed_per_speaker() {
    let mut enc =
        opus::Encoder::new(48_000, opus::Channels::Mono, opus::Application::Voip).unwrap();
    let mut encode = |n: usize| {
        let mut frame = vec![0u8; 400];
        let len = enc.encode(&tone(440.0, n), &mut frame).unwrap();
        frame.truncate(len);
        frame
    };
    let mut m = MuchMixer::new(48_000);
    let left = |_: u32| Some(-1.0);
    for n in 0..5 {
        assert_eq!(
            m.decode(&packet(KIND_OPUS, 1, &encode(n)), &left).len(),
            960
        );
    }
    let next = packet(KIND_OPUS, 1, &encode(7));
    let out = m.conceal(&next, 2, &left);
    assert_eq!(out.len(), 2 * 960, "two packets' worth");
    let e = |c: usize| out.iter().map(|x| f64::from(x[c]).powi(2)).sum::<f64>();
    assert!(e(0) > 0.0, "something is heard");
    assert!(e(0) > 4.0 * e(1), "on the speaker's side");
    // A long gap is concealed for five packets at most.
    assert_eq!(m.conceal(&next, 9, &left).len(), 5 * 960);
    // Nobody heard yet, or nothing that parses: nothing made up.
    assert!(
        m.conceal(&packet(KIND_OPUS, 9, &encode(8)), 2, &left)
            .is_empty()
    );
    assert!(m.conceal(&[3, 1, 2], 2, &left).is_empty());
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
