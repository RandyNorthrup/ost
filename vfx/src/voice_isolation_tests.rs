// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! More voice isolation tests (TASK-0536): the WAV reader, resampler, speech
//! detection, fbank framing and the isolator's decisions and gain. The real
//! CAM++ model isn't in the repository (OST downloads it); a tiny stand-in
//! (each mel bin's energy over time, after the mean is taken away) lets the
//! embedding, profile and isolator code run here and in CI.

use super::*;
use crate::more_tests::onnx;
use std::time::Duration;

/// The stand-in speaker model: `[1, T, 80]` features in, each bin's sum of
/// squares over time (`[1, 80]`) out, so voices with their energy in other
/// bins come out apart.
fn speaker_model() -> Vec<u8> {
    onnx::model(
        &[onnx::node(
            "ReduceSumSquare",
            &["x"],
            &["y"],
            &[onnx::attr_ints("axes", &[1]), onnx::attr_int("keepdims", 0)],
        )],
        &[],
        onnx::FLOAT,
        onnx::FLOAT,
        0,
    )
}

fn embedder() -> SpeakerEmbedder {
    SpeakerEmbedder::new(&speaker_model()).expect("the stand-in model loads")
}

/// The stand-in model as the process's, for the code that takes it from
/// there; false (skipped) when the real model's tests use it.
fn shared_stand_in() -> bool {
    if std::env::var_os("OST_VOICE_ISOLATION_MODEL").is_some() {
        eprintln!("skipped: OST_VOICE_ISOLATION_MODEL is set (the real model's tests own it)");
        return false;
    }
    static LOADED: OnceLock<()> = OnceLock::new();
    LOADED.get_or_init(|| {
        // Until a model is loaded, everything that needs one says so.
        assert!(!model_loaded());
        assert!(SpeakerEmbedder::shared().is_err());
        let e = Isolator::new(vec![0.0; EMBEDDING_DIM], 48_000)
            .err()
            .unwrap();
        assert!(e.to_string().contains("isn't loaded"), "{e}");
        let e = profile_embedding(&wav_pcm16(SAMPLE_RATE, &owner(1.5, SAMPLE_RATE))).unwrap_err();
        assert!(e.to_string().contains("isn't loaded"), "{e}");
        // A broken model isn't taken.
        assert!(load_model(b"not a model").is_err());
        assert!(!model_loaded());
        load_model(&speaker_model()).unwrap();
        assert!(model_loaded());
    });
    true
}

const AMP: f64 = 0.5;

/// A voice-like test signal, `secs` long at `rate`: a `hz` tone that comes
/// and goes every 80 ms (with soft edges), over a steady noise floor at
/// about −40 dBFS. Only the mel bins around the tone change over time.
fn voice(hz: f64, secs: f64, rate: u32) -> Vec<f32> {
    let n = (secs * rate as f64).round() as usize;
    let mut seed = 12_345u32;
    (0..n)
        .map(|i| {
            let t = i as f64 / rate as f64;
            let gate = (3.0 * (2.0 * std::f64::consts::PI * t / 0.16).sin()).clamp(0.0, 1.0);
            let tone = AMP * gate * (2.0 * std::f64::consts::PI * hz * t).sin();
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = 0.02 * ((seed >> 8) as f64 / (1u32 << 24) as f64 * 2.0 - 1.0);
            (tone + noise) as f32
        })
        .collect()
}

/// The profile owner's "voice" (low) and someone else's (higher).
fn owner(secs: f64, rate: u32) -> Vec<f32> {
    voice(300.0, secs, rate)
}

fn other(secs: f64, rate: u32) -> Vec<f32> {
    voice(1800.0, secs, rate)
}

fn tone(hz: f64, amp: f64, n: usize, rate: u32) -> Vec<f32> {
    (0..n)
        .map(|i| (amp * (2.0 * std::f64::consts::PI * hz * i as f64 / rate as f64).sin()) as f32)
        .collect()
}

fn to_i16(x: &[f32]) -> Vec<i16> {
    x.iter().map(|&s| (s * 32767.0).round() as i16).collect()
}

/// A WAV of chunks after the RIFF header.
fn riff(chunks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
    let mut body = b"WAVE".to_vec();
    for (id, data) in chunks {
        body.extend_from_slice(*id);
        body.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(data);
        if data.len() % 2 == 1 {
            body.push(0);
        }
    }
    let mut w = b"RIFF".to_vec();
    w.extend_from_slice(&(body.len() as u32).to_le_bytes());
    w.extend_from_slice(&body);
    w
}

fn fmt(tag: u16, channels: u16, rate: u32, bits: u16) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(&tag.to_le_bytes());
    f.extend_from_slice(&channels.to_le_bytes());
    f.extend_from_slice(&rate.to_le_bytes());
    f.extend_from_slice(&(rate * channels as u32 * bits as u32 / 8).to_le_bytes());
    f.extend_from_slice(&(channels * bits / 8).to_le_bytes());
    f.extend_from_slice(&bits.to_le_bytes());
    f
}

fn pcm16_bytes(s: &[i16]) -> Vec<u8> {
    s.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn wav_pcm16(rate: u32, pcm: &[f32]) -> Vec<u8> {
    riff(&[
        (b"fmt ", &fmt(1, 1, rate, 16)),
        (b"data", &pcm16_bytes(&to_i16(pcm))),
    ])
}

#[test]
fn wavs_are_read_as_mono_samples() {
    // 16-bit PCM, full scale both ways.
    let w = riff(&[
        (b"fmt ", &fmt(1, 1, 16_000, 16)),
        (b"data", &pcm16_bytes(&[i16::MIN, 16384, 0, -16384])),
    ]);
    assert_eq!(read_wav(&w).unwrap(), (vec![-1.0, 0.5, 0.0, -0.5], 16_000));
    // 32-bit float stereo: the channels mixed down.
    let floats: Vec<u8> = [0.5f32, -0.25, 1.0, 1.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let w = riff(&[(b"fmt ", &fmt(3, 2, 48_000, 32)), (b"data", &floats)]);
    assert_eq!(read_wav(&w).unwrap(), (vec![0.125, 1.0], 48_000));
    // WAVE_FORMAT_EXTENSIBLE: the sub-format decides (PCM here), and a
    // chunk of odd size before the data is skipped with its pad byte.
    let mut ext = fmt(0xFFFE, 1, 22_050, 16);
    ext.extend_from_slice(&22u16.to_le_bytes());
    ext.extend_from_slice(&16u16.to_le_bytes());
    ext.extend_from_slice(&4u32.to_le_bytes());
    ext.extend_from_slice(&1u16.to_le_bytes());
    ext.extend_from_slice(&[0; 14]);
    let w = riff(&[
        (b"fmt ", &ext),
        (b"LIST", b"odd"),
        (b"data", &pcm16_bytes(&[8192])),
    ]);
    assert_eq!(read_wav(&w).unwrap(), (vec![0.25], 22_050));
    // No channels is taken as one; a trailing half sample is dropped.
    let mut data = pcm16_bytes(&[16384, 16384]);
    data.push(7);
    let w = riff(&[(b"fmt ", &fmt(1, 0, 8_000, 16)), (b"data", &data)]);
    assert_eq!(read_wav(&w).unwrap(), (vec![0.5, 0.5], 8_000));
    // A data chunk saying it is longer than the file: what is there.
    let mut w = wav_pcm16(16_000, &[0.5, 0.5]);
    let at = w.len() - 8;
    w[at..at + 4].copy_from_slice(&1000u32.to_le_bytes());
    let (pcm, _) = read_wav(&w).unwrap();
    assert_eq!(pcm.len(), 2);
}

#[test]
fn broken_or_unsupported_wavs_are_refused() {
    let err = |w: &[u8]| read_wav(w).unwrap_err().to_string();
    assert_eq!(err(b"RIFF"), "not a WAV file");
    assert_eq!(err(b"RIFX\0\0\0\0WAVEfmt "), "not a WAV file");
    assert_eq!(err(b"RIFF\0\0\0\0AVI LIST"), "not a WAV file");
    assert_eq!(
        err(&riff(&[(b"data", &[0, 0])])),
        "WAV data before its format"
    );
    assert_eq!(
        err(&riff(&[(b"fmt ", &fmt(1, 1, 16_000, 16))])),
        "WAV without data"
    );
    // A format chunk too short to read is no format.
    assert_eq!(
        err(&riff(&[(b"fmt ", &[1, 0, 1, 0]), (b"data", &[0, 0])])),
        "WAV data before its format"
    );
    assert_eq!(
        err(&riff(&[
            (b"fmt ", &fmt(1, 1, 16_000, 8)),
            (b"data", &[0, 0])
        ])),
        "unsupported WAV format 1 with 8 bits"
    );
    assert_eq!(
        err(&riff(&[
            (b"fmt ", &fmt(3, 1, 16_000, 64)),
            (b"data", &[0; 8])
        ])),
        "unsupported WAV format 3 with 64 bits"
    );
    assert_eq!(
        err(&riff(&[
            (b"fmt ", &fmt(1, 1, 400_000, 16)),
            (b"data", &[0, 0])
        ])),
        "unsupported WAV sample rate 400000"
    );
}

#[test]
fn similarity_is_the_cosine() {
    assert_eq!(cosine(&[1.0, 0.0], &[2.0, 0.0]), 1.0);
    assert_eq!(cosine(&[1.0, 0.0], &[-3.0, 0.0]), -1.0);
    assert_eq!(cosine(&[1.0, 0.0], &[0.0, 5.0]), 0.0);
    assert!((cosine(&[1.0, 1.0], &[1.0, 0.0]) - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    // Silence (a zero vector) is like nobody.
    assert_eq!(cosine(&[0.0, 0.0], &[1.0, 0.0]), 0.0);
    assert_eq!(cosine(&[1.0, 0.0], &[0.0, 0.0]), 0.0);
}

#[test]
fn fbank_frames_are_kaldis_snipped_edges() {
    assert_eq!(Fbank::frames(0), 0);
    assert_eq!(Fbank::frames(FRAME_LEN - 1), 0);
    assert_eq!(Fbank::frames(FRAME_LEN), 1);
    assert_eq!(Fbank::frames(FRAME_LEN + FRAME_SHIFT - 1), 1);
    assert_eq!(Fbank::frames(FRAME_LEN + FRAME_SHIFT), 2);
    assert_eq!(Fbank::frames(16_000), 98);
    let f = Fbank::default();
    assert!(f.compute(&[0.1; FRAME_LEN - 1]).is_empty());
    // Silence is the floor, ln(f32::EPSILON), in every bin.
    let silent = f.compute(&[0.0; FRAME_LEN + FRAME_SHIFT]);
    assert_eq!(silent.len(), 2 * MEL_BINS);
    assert!(
        silent
            .iter()
            .all(|&v| v == (f32::EPSILON as f64).ln() as f32)
    );
    // A constant (DC) is taken away before anything else: silence too.
    assert_eq!(f.compute(&[0.3; FRAME_LEN]), silent[..MEL_BINS]);
    // Default and new are the same bank.
    let x = tone(1000.0, 0.3, 800, SAMPLE_RATE);
    assert_eq!(Fbank::new().compute(&x), f.compute(&x));
    // The mel scale: 1000 Hz is about 1000 mel.
    assert!((mel(1000.0) - 999.98).abs() < 0.1, "{}", mel(1000.0));
}

#[test]
fn the_resampler_passes_16khz_through_and_brings_others_to_it() {
    // 16 kHz: as it is (the newest sample waits for the next one).
    let mut r = Resampler::new(16_000);
    let mut out = Vec::new();
    r.push([1.0, 2.0, 3.0, 4.0].into_iter(), &mut out);
    assert_eq!(out, [1.0, 2.0, 3.0]);
    r.push([5.0].into_iter(), &mut out);
    assert_eq!(out, [1.0, 2.0, 3.0, 4.0]);
    // 8 kHz: up by two, linear in between.
    let mut r = Resampler::new(8_000);
    let mut out = Vec::new();
    r.push([0.0, 1.0, 0.0].into_iter(), &mut out);
    assert_eq!(out, [0.0, 0.5, 1.0, 0.5]);
    // 48 kHz: a third as many samples (10 ms in, 10 ms out), whatever the
    // chunking, the level of a steady signal and of a low tone kept, a
    // tone above 8 kHz removed.
    for chunk in [480usize, 77] {
        let mut r = Resampler::new(48_000);
        let mut out = Vec::new();
        for c in vec![0.5f32; 48_000].chunks(chunk) {
            r.push(c.iter().copied(), &mut out);
        }
        assert!((out.len() as i32 - 16_000).abs() <= 1, "{}", out.len());
        assert!(out[200..].iter().all(|v| (v - 0.5).abs() < 1e-3));
    }
    let level = |hz: f64| {
        let mut r = Resampler::new(48_000);
        let mut out = Vec::new();
        r.push(tone(hz, 0.5, 48_000, 48_000).into_iter(), &mut out);
        out[1000..].iter().fold(0f32, |m, v| m.max(v.abs()))
    };
    assert!((level(1000.0) - 0.5).abs() < 0.03, "{}", level(1000.0));
    assert!(level(12_000.0) < 0.01, "{}", level(12_000.0));
    // 44.1 kHz: a ramp stays a ramp (linear interpolation between the
    // filtered samples, steps of 2.75625).
    let mut r = Resampler::new(44_100);
    let mut out = Vec::new();
    r.push((0..44_100).map(|i| i as f32 / 44_100.0), &mut out);
    assert!((out.len() as i32 - 16_000).abs() <= 1, "{}", out.len());
    let mid = 8_000;
    let delay = (r.taps.len() / 2) as f32;
    let want = (mid as f32 * 2.75625 - delay) / 44_100.0;
    assert!((out[mid] - want).abs() < 1e-4, "{} vs {want}", out[mid]);
}

#[test]
fn trimming_keeps_the_speech_and_drops_the_pauses() {
    assert!(trim_silence(&[0.5; 319]).is_empty());
    let loud = tone(300.0, 0.5, 8_000, SAMPLE_RATE);
    let mut x = loud.clone();
    x.extend(vec![0.0; 8_000]);
    x.extend(&loud);
    let kept = trim_silence(&x);
    assert_eq!(kept.len(), 16_000);
    assert_eq!(&kept[..8_000], &loud[..]);
    // Quieter speech within 35 dB of the loud stays; quieter than that
    // goes.
    let mut x = loud.clone();
    x.extend(tone(300.0, 0.01, 3_200, SAMPLE_RATE));
    x.extend(tone(300.0, 0.005, 3_200, SAMPLE_RATE));
    assert_eq!(trim_silence(&x).len(), 8_000 + 3_200);
    // A recording that is all near silence (under −60 dBFS) is nothing.
    assert!(trim_silence(&tone(300.0, 0.0004, 16_000, SAMPLE_RATE)).is_empty());
}

#[test]
fn speech_detection_follows_level_noise_floor_and_hiss() {
    let frame = |x: Vec<f32>| to_i16(&x);
    let speech = frame(tone(200.0, 0.5, 480, 48_000));
    let silence = vec![0i16; 480];
    let mut vad = Vad {
        floor_db: -70.0,
        hangover: 0,
    };
    assert!(!vad.update(&silence, 48_000));
    for _ in 0..100 {
        vad.update(&silence, 48_000);
    }
    assert_eq!(vad.floor_db, -90.0, "the floor's bottom");
    assert!(vad.update(&speech, 48_000));
    assert_eq!(vad.hangover, VAD_HANGOVER_FRAMES);
    // It goes on for the hangover after the last voiced frame.
    let after = (0..20).filter(|_| vad.update(&silence, 48_000)).count();
    assert_eq!(after as u32, VAD_HANGOVER_FRAMES - 1);
    // Too quiet to be speech, however far above the floor.
    let quiet = frame(tone(200.0, 0.002, 480, 48_000));
    assert!(!vad.update(&quiet, 48_000));
    // Hiss (crossing zero at every sample) over a −45 dB floor: quiet hiss
    // isn't speech, loud hiss (a fricative) is.
    let hiss = |amp: f32| -> Vec<i16> {
        (0..480)
            .map(|i| ((if i % 2 == 0 { amp } else { -amp }) * 32767.0) as i16)
            .collect()
    };
    let mut vad = Vad {
        floor_db: -45.0,
        hangover: 0,
    };
    assert!(!vad.update(&hiss(0.03), 48_000));
    assert!(vad.update(&hiss(0.2), 48_000));
    // The floor creeps up while it is loud, but never past −35 dB.
    let mut vad = Vad {
        floor_db: -36.0,
        hangover: 0,
    };
    for _ in 0..100 {
        vad.update(&speech, 48_000);
    }
    assert_eq!(vad.floor_db, -35.0);
    // An empty frame is silence, not a division by zero.
    assert!(
        !Vad {
            floor_db: -70.0,
            hangover: 0
        }
        .update(&[], 48_000)
    );
}

#[test]
fn the_threshold_rises_with_the_length_of_speech() {
    assert_eq!(suppress_below(0.0), SUPPRESS_BELOW_SHORT);
    assert_eq!(suppress_below(WINDOW_MIN_S), SUPPRESS_BELOW_SHORT);
    assert!((suppress_below(1.0) - 0.26).abs() < 1e-6);
    assert_eq!(suppress_below(WINDOW_MAX_S), SUPPRESS_BELOW_LONG);
    assert_eq!(suppress_below(10.0), SUPPRESS_BELOW_LONG);
}

#[test]
fn the_stand_in_embedder_tells_the_voices_apart() {
    let e = embedder();
    let err = e.embed(&[0.1; MIN_EMBED_SAMPLES - 1]).unwrap_err();
    assert!(err.to_string().contains("too little audio"), "{err}");
    let a = e.embed(&owner(1.5, SAMPLE_RATE)).unwrap();
    assert_eq!(a.len(), MEL_BINS);
    assert!((a.iter().map(|v| v * v).sum::<f32>() - 1.0).abs() < 1e-4);
    assert_eq!(e.embed(&owner(1.5, SAMPLE_RATE)).unwrap(), a);
    let same = cosine(&a, &e.embed(&owner(0.5, SAMPLE_RATE)).unwrap());
    let diff = cosine(&a, &e.embed(&other(1.5, SAMPLE_RATE)).unwrap());
    let diff_short = cosine(&a, &e.embed(&other(0.5, SAMPLE_RATE)).unwrap());
    eprintln!("same {same}, other {diff}, other 0.5 s {diff_short}");
    assert!(same > 0.8, "{same}");
    assert!(diff < 0.15 && diff_short < 0.15, "{diff} {diff_short}");
    // A broken model isn't one.
    assert!(SpeakerEmbedder::new(b"\x08\x07garbage").is_err());
}

/// The profile embedding padded to EMBEDDING_DIM (the stand-in gives one
/// value per mel bin).
fn padded(mut e: Vec<f32>) -> Vec<f32> {
    e.resize(EMBEDDING_DIM, 0.0);
    e
}

#[test]
fn profiles_are_embedded_from_their_speech() {
    if !shared_stand_in() {
        return;
    }
    let e = embedder();
    // 16 kHz: the speech, its pauses trimmed.
    let mut x = owner(1.2, SAMPLE_RATE);
    x.extend(vec![0.0; 16_000]);
    let p = profile_embedding(&wav_pcm16(SAMPLE_RATE, &x)).unwrap();
    let pcm = read_wav(&wav_pcm16(SAMPLE_RATE, &x)).unwrap().0;
    assert_eq!(p, e.embed(&trim_silence(&pcm)).unwrap());
    // 48 kHz is brought to 16 kHz first: much the same profile.
    let p48 = profile_embedding(&wav_pcm16(48_000, &owner(1.2, 48_000))).unwrap();
    assert!(cosine(&p, &p48) > 0.95, "{}", cosine(&p, &p48));
    // Under a second of speech is too little.
    let err = profile_embedding(&wav_pcm16(SAMPLE_RATE, &owner(0.9, SAMPLE_RATE))).unwrap_err();
    assert!(err.to_string().contains("under a second"), "{err}");
}

#[test]
fn the_isolator_needs_a_profile_and_a_rate() {
    let e = Isolator::new(vec![0.0; 10], 48_000).err().unwrap();
    assert!(e.to_string().contains("512"), "{e}");
    let e = Isolator::new(vec![0.0; EMBEDDING_DIM], 7_999)
        .err()
        .unwrap();
    assert!(e.to_string().contains("unsupported rate 7999"), "{e}");
}

fn decision(iso: &Isolator, len_s: f32, similarity: Option<f32>, short: Option<f32>) -> Decision {
    Decision {
        spurt: iso.spurt,
        len_s,
        similarity,
        short,
        pcm: Vec::new(),
    }
}

#[test]
fn decisions_suppress_below_the_threshold_and_restore_with_a_margin() {
    if !shared_stand_in() {
        return;
    }
    let mut iso = Isolator::new(vec![1.0; EMBEDDING_DIM], 48_000).unwrap();
    assert_eq!(iso.stats(), IsolatorStats::default());
    // The model failed: never held back, nothing counted.
    iso.stats.suppressing = true;
    iso.decide(&decision(&iso, 1.5, None, None));
    assert!(!iso.stats.suppressing);
    assert_eq!((iso.stats.decisions, iso.stats.similarity), (0, None));
    // Clearly the owner over a full window: passed, and settled (checked
    // less often).
    iso.decide(&decision(&iso, 1.5, Some(0.5), None));
    assert!(!iso.stats.suppressing && iso.settled);
    assert_eq!((iso.stats.decisions, iso.stats.similarity), (1, Some(0.5)));
    // Not settled on a short window, nor near the threshold.
    iso.decide(&decision(&iso, 1.0, Some(0.9), None));
    assert!(!iso.settled);
    iso.decide(&decision(&iso, 1.5, Some(0.4), None));
    assert!(!iso.settled && !iso.stats.suppressing);
    // Half a second of speech is judged on the lower threshold.
    iso.decide(&decision(&iso, 0.5, Some(0.23), None));
    assert!(!iso.stats.suppressing);
    iso.decide(&decision(&iso, 0.5, Some(0.21), None));
    assert!(iso.stats.suppressing);
    // Suppressing: just over the threshold isn't enough to come back...
    iso.decide(&decision(&iso, 1.5, Some(0.35), Some(0.29)));
    assert!(iso.stats.suppressing);
    // ...the margin over it is...
    iso.decide(&decision(&iso, 1.5, Some(0.39), None));
    assert!(!iso.stats.suppressing);
    // ...or the newest half second alone clearly the owner's.
    iso.decide(&decision(&iso, 1.5, Some(0.1), None));
    assert!(iso.stats.suppressing && iso.settled);
    iso.decide(&decision(&iso, 1.5, Some(0.1), Some(0.31)));
    assert!(!iso.stats.suppressing);
    assert_eq!(iso.stats.decisions, 9);
}

#[test]
fn the_gain_fades_out_over_20_ms_and_back_over_5() {
    if !shared_stand_in() {
        return;
    }
    let mut iso = Isolator::new(vec![1.0; EMBEDDING_DIM], 48_000).unwrap();
    let speech = to_i16(&owner(0.01, 48_000));
    // The first frame of speech starts a talk spurt, passed.
    let mut f = speech.clone();
    iso.process(&mut f);
    assert_eq!(f, speech);
    assert!(iso.stats.speech && iso.spurt == 1);
    // Someone else: faded, sample by sample, to −60 dB over 20 ms.
    iso.decide(&decision(&iso, 1.5, Some(0.0), None));
    let mut gain = 1.0f32;
    for frame in 0..3 {
        let mut f = speech.clone();
        iso.process(&mut f);
        let want: Vec<i16> = speech
            .iter()
            .map(|&s| {
                gain = (gain * iso.attack).max(iso.floor);
                (s as f32 * gain).round() as i16
            })
            .collect();
        assert_eq!(f, want, "frame {frame}");
    }
    assert_eq!(iso.gain, iso.floor);
    assert!((iso.floor - 0.001).abs() < 1e-6);
    assert_eq!(iso.stats.frames_suppressed, 3);
    let mut f = speech.clone();
    iso.process(&mut f);
    assert!(f.iter().all(|s| s.abs() <= 17), "{f:?}");
    // Back: to full level within 5 ms, then untouched.
    iso.decide(&decision(&iso, 1.5, Some(0.9), None));
    let mut f = speech.clone();
    iso.process(&mut f);
    assert_eq!(&f[250..], &speech[250..]);
    assert!(
        f[10..100]
            .iter()
            .zip(&speech[10..100])
            .all(|(a, b)| a.abs() < b.abs() || *b == 0)
    );
    assert_eq!(iso.gain, 1.0);
    let mut f = speech.clone();
    iso.process(&mut f);
    assert_eq!(f, speech);
    assert_eq!(iso.stats.frames_suppressed, 4);
}

#[test]
fn requests_wait_while_the_model_is_busy() {
    if !shared_stand_in() {
        return;
    }
    let mut iso = Isolator::new(vec![1.0; EMBEDDING_DIM], 48_000).unwrap();
    // The worker's queue full: the window is kept for the next frame.
    let (full, queue) = mpsc::sync_channel(1);
    full.send(Request {
        spurt: 0,
        pcm: Vec::new(),
        short: false,
    })
    .unwrap();
    iso.requests = full;
    let speech = to_i16(&owner(0.6, 48_000));
    for f in speech.chunks_exact(480) {
        iso.process(&mut f.to_vec());
    }
    assert_eq!(iso.spurt_len, 60 * 160);
    assert_eq!(iso.since_request, 60 * 160, "never sent");
    assert_eq!(
        iso.spare.as_ref().map(Vec::len),
        Some(9600),
        "the window kept"
    );
    // The worker gone: the same.
    drop(queue);
    iso.process(&mut speech[..480].to_vec());
    assert_eq!(iso.since_request, 61 * 160);
    assert_eq!(iso.spare.as_ref().map(Vec::len), Some(9760));
    // A decision for an earlier talk spurt is ignored (its buffer reused).
    let (tx, rx) = mpsc::channel();
    iso.decisions = rx;
    tx.send(Decision {
        spurt: iso.spurt - 1,
        len_s: 1.5,
        similarity: Some(0.0),
        short: None,
        pcm: vec![0.0; 3],
    })
    .unwrap();
    iso.process(&mut speech[..480].to_vec());
    assert!(!iso.stats.suppressing);
    assert_eq!(iso.stats.decisions, 0);
    assert_eq!(iso.spare.as_ref().map(Vec::len), Some(3));
}

/// Runs `pcm` (48 kHz) through the isolator in 10 ms frames as if its
/// worker were quick: each request's decision is in for the next frame.
fn run(
    iso: &mut Isolator,
    pump: &mpsc::Sender<Decision>,
    real: &mpsc::Receiver<Decision>,
    pcm: &[i16],
) -> Vec<i16> {
    let mut out = pcm.to_vec();
    for f in out.chunks_exact_mut(480) {
        iso.process(f);
        if iso.stats.speech && iso.since_request == 0 {
            let d = real
                .recv_timeout(Duration::from_secs(30))
                .expect("the worker's decision");
            pump.send(d).unwrap();
        }
    }
    out
}

#[test]
fn the_isolator_keeps_the_owner_and_fades_someone_else() {
    if !shared_stand_in() {
        return;
    }
    let profile = padded(embedder().embed(&owner(2.0, SAMPLE_RATE)).unwrap());
    let mut iso = Isolator::new(profile, 48_000).unwrap();
    let (pump, rx) = mpsc::channel();
    let real = std::mem::replace(&mut iso.decisions, rx);
    // The owner talks for 2 s: never touched. Judged from 0.5 s on every
    // 160 ms, then (a clear answer on a full window) every 480 ms.
    let a = to_i16(&owner(2.0, 48_000));
    assert_eq!(run(&mut iso, &pump, &real, &a), a);
    let s = iso.stats();
    assert!(!s.suppressing && s.speech, "{s:?}");
    assert_eq!(s.decisions, 8, "{s:?}");
    assert!(s.similarity.unwrap() > 0.8, "{s:?}");
    assert!(iso.settled);
    // Someone else takes over without a pause: faded once judged, at the
    // latest when the window is all theirs.
    let b = to_i16(&other(3.0, 48_000));
    let out = run(&mut iso, &pump, &real, &b);
    let s = iso.stats();
    assert!(s.suppressing, "{s:?}");
    assert!(s.similarity.unwrap() < SUPPRESS_BELOW_LONG, "{s:?}");
    assert!(out[..4_800] == b[..4_800], "not at once");
    eprintln!("after the other voice: {s:?}");
    assert!(
        out[200 * 480..].iter().all(|v| v.abs() <= 17),
        "faded to −60 dB"
    );
    assert!(s.frames_suppressed >= 100, "{s:?}");
    // The owner again: back as soon as the newest half second is theirs.
    let c = to_i16(&owner(2.0, 48_000));
    let out = run(&mut iso, &pump, &real, &c);
    let s = iso.stats();
    eprintln!("after the owner again: {s:?}");
    assert!(!s.suppressing, "{s:?}");
    assert_eq!(out[170 * 480..], c[170 * 480..]);
    // A pause ends the talk spurt: the next voice is passed until judged.
    let quiet = vec![0i16; 80 * 480];
    assert_eq!(run(&mut iso, &pump, &real, &quiet), quiet);
    assert!(!iso.stats().speech);
    let spurt = iso.spurt;
    let d = to_i16(&other(0.45, 48_000));
    assert_eq!(run(&mut iso, &pump, &real, &d), d);
    let s = iso.stats();
    assert_eq!(iso.spurt, spurt + 1);
    assert!(!s.suppressing && s.similarity.is_none(), "{s:?}");
}
