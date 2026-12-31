// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The ring and the chime against a real PipeWire server: the device
//! fixtures' (tools/coverage/fixtures.sh) speakers, null sinks whose
//! monitors are recorded (pw-record), so what plays is heard nowhere else.
//! Ignored unless built for the Coverage workflow (`--cfg ost_coverage`),
//! which starts the fixtures first; elsewhere, start them and run with
//! `--include-ignored`.

use super::*;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// One test at a time: they share the speakers and the Secondary Ringer.
static SPEAKERS: Mutex<()> = Mutex::new(());

/// The fixtures' speakers' names, as the device list has them (their
/// descriptions): (the default speaker, another one). Without the fixtures
/// a ring would reach the machine's own speaker, so the test stops first.
fn speakers() -> (String, String) {
    for v in ["PIPEWIRE_RUNTIME_DIR", "PIPEWIRE_REMOTE"] {
        assert!(
            std::env::var_os(v).is_none(),
            "{v} is set: PipeWire's own server, not the fixtures', could play the ring"
        );
    }
    let _fixtures = std::env::var("OST_FIXTURE_SPEAKER_NODE")
        .expect("OST_FIXTURE_SPEAKER_NODE (start tools/coverage/fixtures.sh first)");
    let listed = super::super::audio::query_device_picture()
        .expect("PipeWire answers")
        .outputs;
    for name in ["OST fixture speaker", "OST fixture ringer"] {
        assert!(
            listed.iter().any(|d| d == name),
            "{name} isn't in {listed:?}"
        );
    }
    ("OST fixture speaker".into(), "OST fixture ringer".into())
}

/// What a speaker plays for `secs`, from its monitor: 8 kHz mono, counted
/// from pw-record's first samples (its stream linked), not its start.
struct Recording {
    child: Child,
    path: PathBuf,
    node: String,
    secs: f32,
    /// When the first samples were in the file.
    began: Instant,
    /// How long pw-record took to get them there.
    took: Duration,
}

/// The longest pw-record may take to link its stream and write samples.
const RECORD_START: Duration = Duration::from_secs(5);

/// The samples in a WAV file pw-record is writing, if its data chunk has
/// begun.
fn wav_samples(bytes: &[u8]) -> Option<&[u8]> {
    let data = bytes.windows(4).position(|w| w == b"data")? + 8;
    bytes.get(data..).filter(|d| !d.is_empty())
}

/// Ask a process to end (TERM, so pw-record finishes its file).
fn terminate(child: &Child) {
    let _ = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status();
}

fn record(node_env: &str, secs: f32) -> Recording {
    let node = std::env::var(node_env).expect(node_env);
    let path = std::env::temp_dir().join(format!(
        "ost-ringtone-{}-{node}-{}.wav",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let spawned = Instant::now();
    let mut child = Command::new("pw-record")
        .args(["--target", &node, "-P", "{ stream.capture.sink=true }"])
        .args(["--rate", "8000", "--channels", "1", "--format", "s16"])
        .arg(&path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("pw-record (PipeWire's tools) starts");
    // Nothing plays before its stream is linked: its first samples are in.
    while std::fs::read(&path)
        .ok()
        .and_then(|b| wav_samples(&b).map(|_| ()))
        .is_none()
    {
        if spawned.elapsed() > RECORD_START {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_file(&path);
            panic!("pw-record didn't start: no samples from {node} in {RECORD_START:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Recording {
        child,
        path,
        node,
        secs,
        began: Instant::now(),
        took: spawned.elapsed(),
    }
}

impl Recording {
    /// The samples, once `secs` have passed since the first ones.
    fn samples(mut self) -> Vec<i16> {
        let end = self.began + Duration::from_secs_f32(self.secs);
        std::thread::sleep(end.saturating_duration_since(Instant::now()));
        terminate(&self.child);
        let asked = Instant::now();
        while self.child.try_wait().expect("pw-record's state").is_none() {
            if asked.elapsed() > RECORD_START {
                let _ = self.child.kill();
                let _ = self.child.wait();
                panic!("pw-record didn't end when asked");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let bytes = std::fs::read(&self.path).expect("the recording");
        let _ = std::fs::remove_file(&self.path);
        let samples: Vec<i16> = wav_samples(&bytes)
            .expect("a WAV data chunk with samples")
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect();
        // (How long pw-record took to start, for the limit's room on a
        // slow machine.)
        eprintln!(
            "recording {}: started in {} ms; {:.2} s of {:.2} s heard",
            self.node,
            self.took.as_millis(),
            samples.len() as f32 / RATE,
            self.secs
        );
        samples
    }
}

/// The power of `hz` in `s` at 8 kHz (Goertzel), per sample.
fn power(s: &[i16], hz: f32) -> f32 {
    let w = TAU * hz / RATE;
    let (mut a, mut b) = (0f32, 0f32);
    for &x in s {
        let n = x as f32 + 2.0 * w.cos() * a - b;
        b = a;
        a = n;
    }
    (a * a + b * b - 2.0 * w.cos() * a * b) / s.len().max(1) as f32
}

fn peak(s: &[i16]) -> u16 {
    s.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0)
}

/// The ring's chord: both its notes, far above a note it doesn't have.
fn rings(s: &[i16]) -> bool {
    let other = power(s, 650.0).max(1.0);
    peak(s) > 1000 && TONES_HZ.iter().all(|&f| power(s, f) > 20.0 * other)
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_ring_plays_its_chord_on_the_speaker_until_it_is_dropped() {
    let _one = SPEAKERS.lock().unwrap_or_else(|e| e.into_inner());
    speakers();
    set_secondary(None);
    let heard = record("OST_FIXTURE_SPEAKER_NODE", 2.0);
    let ring = Ringtone::start().expect("the default speaker");
    let s = heard.samples();
    assert!(
        rings(&s),
        "peak {}, 523 Hz {}, 784 Hz {}, 650 Hz {}",
        peak(&s),
        power(&s, 523.25),
        power(&s, 783.99),
        power(&s, 650.0)
    );
    drop(ring);
    std::thread::sleep(Duration::from_millis(500));
    let after = record("OST_FIXTURE_SPEAKER_NODE", 1.5).samples();
    assert!(peak(&after) < 50, "still ringing: peak {}", peak(&after));
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn the_secondary_ringer_rings_with_the_speaker() {
    let _one = SPEAKERS.lock().unwrap_or_else(|e| e.into_inner());
    let (_, ringer) = speakers();
    set_secondary(Some(ringer.clone()));
    assert_eq!(secondary(), Some(ringer));
    let (main, second) = (
        // (the speaker's from before the ringer's starts)
        record("OST_FIXTURE_SPEAKER_NODE", 3.0),
        record("OST_FIXTURE_RINGER_NODE", 1.6),
    );
    let ring = Ringtone::start().expect("the speakers");
    let (main, second) = (main.samples(), second.samples());
    drop(ring);
    set_secondary(None);
    assert!(rings(&main), "the speaker: peak {}", peak(&main));
    assert!(
        rings(&second),
        "the Secondary Ringer: peak {}",
        peak(&second)
    );
    // Without one, only the speaker rings.
    std::thread::sleep(Duration::from_millis(500));
    let second = record("OST_FIXTURE_RINGER_NODE", 1.6);
    let ring = Ringtone::start().expect("the speaker");
    let second = second.samples();
    drop(ring);
    assert!(
        peak(&second) < 50,
        "the ringer rang: peak {}",
        peak(&second)
    );
}

#[test]
#[cfg_attr(
    not(ost_coverage),
    ignore = "needs the device fixtures (tools/coverage/fixtures.sh)"
)]
fn a_chime_plays_the_chord_once_and_stops() {
    let _one = SPEAKERS.lock().unwrap_or_else(|e| e.into_inner());
    speakers();
    let heard = record("OST_FIXTURE_SPEAKER_NODE", 3.0);
    chime();
    let s = heard.samples();
    // It starts as the recording does: its 400 ms tone, 200 ms of quiet
    // and the 300 ms its device is kept are in the first second and a
    // half, and nothing after.
    let (tone, rest) = s.split_at(s.len().min(12_000));
    assert!(rings(tone), "the chime: peak {}", peak(tone));
    assert!(
        rest.len() > 4000 && peak(rest) < 50,
        "after the chime: {} samples, peak {}",
        rest.len(),
        peak(rest)
    );
}
