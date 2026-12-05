//! `--video-item-test=<dir>` and `--video-item-bench=<tiles>` (test
//! harness builds): synthetic frames for qml/VideoItemTest.qml's
//! VideoFrame items, and after the run, the checks of what it grabbed (or
//! the bench's numbers).
//!
//! The test feeds two streams: "vt-a" (200 x 100, red | blue; then
//! 100 x 50, blue | red; then cleared) and "vt-mask" (200 x 100, its left
//! half transparent, its right half blue). Each next step starts once the
//! QML has grabbed the last one, so nothing depends on timing.
//!
//! The bench feeds `<tiles>` streams of moving test frames at 30 fps and
//! prints VIDEOBENCH lines: the process's and each busy thread's CPU, how
//! many frames were drawn, and how long a frame took from being published
//! to being drawn (uploaded; the next vsync shows it).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use teams_cli::calling::frames;

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const GREEN: [u8; 3] = [0, 255, 0];
const BAR: [u8; 3] = [0x1f, 0x1f, 0x1f];

pub enum Run {
    Test(PathBuf),
    Bench,
}

/// Start feeding frames if `args` ask for a run; which QML to load is
/// then qml/VideoItemTest.qml.
pub fn start(args: &[String]) -> Option<Run> {
    let value = |k: &str| {
        args.iter()
            .find_map(|a| a.strip_prefix(&format!("--{k}=")).map(str::to_string))
    };
    if let Some(dir) = value("video-item-test") {
        let dir = PathBuf::from(dir);
        std::fs::create_dir_all(&dir).ok()?;
        for e in std::fs::read_dir(&dir).ok()?.flatten() {
            if e.path().extension().is_some_and(|x| x == "png") {
                let _ = std::fs::remove_file(e.path());
            }
        }
        let watch = dir.clone();
        std::thread::spawn(move || feed_test(&watch));
        return Some(Run::Test(dir));
    }
    let tiles: usize = value("video-item-bench")?.parse().ok()?;
    let secs: u64 = value("video-item-bench-secs")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let (w, h) = value("video-item-bench-size")
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280u32, 720u32));
    BENCH.store(true, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("ost-bench-feed".into())
        .spawn(move || feed_bench(tiles, w, h, secs))
        .ok()?;
    Some(Run::Bench)
}

/// A `w` x `h` frame, its left half `left` (alpha `left_alpha`), its right
/// half `right`.
fn halves(w: u32, h: u32, left: [u8; 3], left_alpha: u8, right: [u8; 3]) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h * 4) as usize);
    for _ in 0..h {
        for x in 0..w {
            if x < w / 2 {
                v.extend_from_slice(&[left[0], left[1], left[2], left_alpha]);
            } else {
                v.extend_from_slice(&[right[0], right[1], right[2], 255]);
            }
        }
    }
    v
}

fn wait_for(dir: &Path, step: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if grabbed(dir, step).is_some() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

fn grabbed(dir: &Path, step: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&format!("{step}-")) && n.ends_with(".png"))
        })
}

fn feed_test(dir: &Path) {
    frames::publish("vt-mask", 200, 100, halves(200, 100, RED, 0, BLUE));
    frames::publish("vt-a", 200, 100, halves(200, 100, RED, 255, BLUE));
    if !wait_for(dir, "1") {
        return;
    }
    frames::publish("vt-a", 100, 50, halves(100, 50, BLUE, 255, RED));
    if !wait_for(dir, "2") {
        return;
    }
    frames::clear("vt-a");
}

/// A pixel check: at (x, y) of the 330 x 220 window, `want` (each channel
/// within 40).
struct Want(&'static str, u32, u32, [u8; 3]);

/// What each grab must show; the rounded corner only with a GPU (RHI)
/// renderer (the software one draws square corners).
fn wants(step: &str, rhi: bool) -> Vec<Want> {
    match step {
        "1" => vec![
            Want("fill: cropped left", 25, 50, RED),
            Want("fill: cropped right", 75, 50, BLUE),
            Want("between tiles", 105, 50, GREEN),
            Want("fit: bar above", 135, 10, BAR),
            Want("fit: left", 135, 50, RED),
            Want("fit: right", 185, 50, BLUE),
            Want("fit: bar below", 185, 90, BAR),
            Want("mirrored: left", 245, 50, BLUE),
            Want("mirrored: right", 295, 50, RED),
            Want("rounded: inside", 25, 160, RED),
            Want("rounded: corner", 1, 111, if rhi { GREEN } else { RED }),
            Want("fit without bars: above", 135, 120, GREEN),
            Want("fit without bars: picture", 135, 160, RED),
            Want("alpha: transparent half", 245, 160, GREEN),
            Want("alpha: opaque half", 295, 160, BLUE),
        ],
        "2" => vec![
            Want("new frame without a timer: left", 25, 50, BLUE),
            Want("new frame without a timer: right", 75, 50, RED),
            Want("new frame, fitted", 135, 50, BLUE),
        ],
        _ => vec![
            Want("cleared: nothing drawn", 25, 50, GREEN),
            Want("cleared: nothing drawn (fit)", 135, 50, GREEN),
            Want("other stream still drawn", 295, 160, BLUE),
        ],
    }
}

/// Check the grabs; the process's exit status (0: all passed).
fn check(dir: &Path) -> i32 {
    let mut failed = 0;
    for step in ["1", "2", "3"] {
        let Some(path) = grabbed(dir, step) else {
            println!("VIDEOTEST FAIL step {step}: no grab");
            return 1;
        };
        let rhi = path.to_string_lossy().ends_with("-rhi.png");
        let Some((w, h, px)) = decode(&path) else {
            println!("VIDEOTEST FAIL step {step}: unreadable grab");
            return 1;
        };
        let (sx, sy) = (w as f64 / 330.0, h as f64 / 220.0);
        for Want(what, x, y, want) in wants(step, rhi) {
            let (px_x, px_y) = (
                ((x as f64 + 0.5) * sx) as usize,
                ((y as f64 + 0.5) * sy) as usize,
            );
            let i = (px_y * w as usize + px_x) * 4;
            let got = [px[i], px[i + 1], px[i + 2]];
            let ok = got
                .iter()
                .zip(want)
                .all(|(g, w)| (*g as i32 - w as i32).abs() <= 40);
            println!(
                "VIDEOTEST {} step {step} ({}) {what} at {x},{y}: got {got:?}, want {want:?}",
                if ok { "ok" } else { "FAIL" },
                if rhi { "rhi" } else { "software" },
            );
            if !ok {
                failed += 1;
            }
        }
    }
    println!("VIDEOTEST {}", if failed == 0 { "PASS" } else { "FAIL" });
    i32::from(failed != 0)
}

/// An RGBA picture from a PNG (8-bit RGB or RGBA).
fn decode(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let mut dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).ok()?));
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let px = match info.color_type {
        png::ColorType::Rgba => buf[..(w * h * 4) as usize].to_vec(),
        png::ColorType::Rgb => buf[..(w * h * 3) as usize]
            .chunks(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        _ => return None,
    };
    Some((w, h, px))
}

// OST_VIDEO_STAMP=1: glass-to-draw latency in a real call. The cameras
// show the wall clock (10 ms units, mod 65536) as 16 black/white blocks
// across the middle 60% of their top half, least significant bit on the
// left (an ffmpeg geq pattern fed into a v4l2loopback camera); each drawn
// frame's blocks are read back and compared with the clock now: camera,
// encoding, network, decoding and drawing (all but the last vsync).
// VIDEOSTAMP lines every 150 frames of a stream.

#[derive(Default)]
struct Stamps {
    ms: HashMap<String, Vec<f64>>,
}

fn stamp(key: &str, rgba: &[u8], w: u32, h: u32) {
    static ON: OnceLock<bool> = OnceLock::new();
    if !*ON.get_or_init(|| std::env::var_os("OST_VIDEO_STAMP").is_some()) {
        return;
    }
    let Some(sent) = read_stamp(rgba, w, h) else {
        return;
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| (d.as_millis() / 10) as u64 % 65536)
        .unwrap_or(0);
    let ms = ((now + 65536 - sent) % 65536) as f64 * 10.0;
    // Not a stamped picture (or one far behind): skipped.
    if ms > 5000.0 {
        return;
    }
    static S: OnceLock<Mutex<Stamps>> = OnceLock::new();
    let mut s = S
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let v = s.ms.entry(key.to_string()).or_default();
    v.push(ms);
    if v.len() >= 150 {
        let mut sorted = v.clone();
        sorted.sort_by(f64::total_cmp);
        let mean = sorted.iter().sum::<f64>() / sorted.len() as f64;
        eprintln!(
            "VIDEOSTAMP {key} {w}x{h} n {} mean {mean:.0} p50 {:.0} p95 {:.0} ms",
            sorted.len(),
            sorted[sorted.len() / 2],
            sorted[sorted.len() * 95 / 100]
        );
        v.clear();
    }
}

/// The 16-bit stamp in a frame, if its blocks read clearly.
fn read_stamp(rgba: &[u8], w: u32, h: u32) -> Option<u64> {
    let (w, h) = (w as usize, h as usize);
    let y = h / 4;
    let mut v = 0u64;
    for bit in 0..16 {
        let x = (w as f64 * (0.2 + 0.6 * (bit as f64 + 0.5) / 16.0)) as usize;
        let i = (y * w + x) * 4;
        let p = rgba.get(i..i + 3)?;
        let luma = (p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000;
        match luma {
            0..=70 => {}
            185.. => v |= 1 << bit,
            _ => return None,
        }
    }
    Some(v)
}

// The bench.

static BENCH: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct Stats {
    /// When each (stream, frame) was published.
    sent: HashMap<(String, u64), Instant>,
    /// Published to drawn, per drawn frame.
    latency: Vec<Duration>,
    drawn: u64,
    published: u64,
    /// Per-thread CPU ticks at the start and end of the measured window.
    cpu_start: Option<(Instant, HashMap<String, u64>)>,
    cpu_end: Option<(Instant, HashMap<String, u64>)>,
}

fn stats() -> &'static Mutex<Stats> {
    static S: OnceLock<Mutex<Stats>> = OnceLock::new();
    S.get_or_init(Default::default)
}

/// VideoFrame drew (uploaded) frame `seq` of `key` (`rgba`: `w` x `h`).
pub fn drawn(key: &str, seq: u64, rgba: &[u8], w: u32, h: u32) {
    stamp(key, rgba, w, h);
    if !BENCH.load(Ordering::Relaxed) {
        return;
    }
    let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = s.sent.remove(&(key.to_string(), seq)) {
        s.latency.push(at.elapsed());
        s.drawn += 1;
    }
}

/// CPU ticks so far per thread name (threads of one name summed).
fn thread_ticks() -> HashMap<String, u64> {
    let mut out: HashMap<String, u64> = HashMap::new();
    for e in std::fs::read_dir("/proc/self/task")
        .into_iter()
        .flatten()
        .flatten()
    {
        let Ok(stat) = std::fs::read_to_string(e.path().join("stat")) else {
            continue;
        };
        let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
            continue;
        };
        let name = stat[open + 1..close].to_string();
        let fields: Vec<&str> = stat[close + 2..].split(' ').collect();
        // utime and stime: the stat file's 14th and 15th fields.
        let ticks = fields
            .get(11)
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(0)
            + fields
                .get(12)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
        *out.entry(name).or_default() += ticks;
    }
    out
}

fn feed_bench(tiles: usize, w: u32, h: u32, secs: u64) {
    // A few frames of a moving bar over a gradient, reused in turn.
    let pictures: Vec<Vec<u8>> = (0..6)
        .map(|k| {
            let mut v = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    let bar = (x * 6 / w.max(1)) == k;
                    let g = (y * 255 / h.max(1)) as u8;
                    v.extend_from_slice(&if bar {
                        [255, 255, 255, 255]
                    } else {
                        [(x * 255 / w.max(1)) as u8, g, 128, 255]
                    });
                }
            }
            v
        })
        .collect();
    let keys: Vec<String> = (0..tiles).map(|i| format!("vb-{i}")).collect();
    let start = Instant::now();
    let warmup = Duration::from_secs(3);
    let end = Duration::from_secs(secs.saturating_sub(1).max(4));
    let period = Duration::from_micros(33_333);
    let mut n = 0u64;
    loop {
        let due = start + period * n as u32;
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        let now = start.elapsed();
        if now >= end {
            let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
            s.cpu_end = Some((Instant::now(), thread_ticks()));
            return;
        }
        let measuring = now >= warmup;
        if measuring && stats().lock().is_ok_and(|s| s.cpu_start.is_none()) {
            let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
            s.cpu_start = Some((Instant::now(), thread_ticks()));
        }
        for key in &keys {
            let picture = pictures[(n as usize) % pictures.len()].clone();
            frames::publish(key, w, h, picture);
            if measuring && let Some(f) = frames::latest(key) {
                let mut s = stats().lock().unwrap_or_else(|e| e.into_inner());
                s.sent.insert((key.clone(), f.seq), Instant::now());
                s.published += 1;
            }
        }
        n += 1;
    }
}

fn report_bench() -> i32 {
    let s = stats().lock().unwrap_or_else(|e| e.into_inner());
    let (Some((t0, c0)), Some((t1, c1))) = (&s.cpu_start, &s.cpu_end) else {
        println!("VIDEOBENCH FAIL: the run ended before it was measured");
        return 1;
    };
    let secs = t1.duration_since(*t0).as_secs_f64();
    // Linux's USER_HZ (clock ticks a second) is 100.
    let pct = |ticks: u64| ticks as f64 / 100.0 / secs * 100.0;
    let mut threads: Vec<(String, u64)> = c1
        .iter()
        .map(|(k, v)| (k.clone(), v.saturating_sub(*c0.get(k).unwrap_or(&0))))
        .collect();
    threads.sort_by_key(|(_, t)| std::cmp::Reverse(*t));
    let total: u64 = threads.iter().map(|(_, t)| t).sum();
    let feed: u64 = threads
        .iter()
        .filter(|(n, _)| n.starts_with("ost-bench-feed"))
        .map(|(_, t)| t)
        .sum();
    println!(
        "VIDEOBENCH cpu total {:.1}% without the feed {:.1}% over {secs:.1}s",
        pct(total),
        pct(total - feed)
    );
    for (name, t) in threads.iter().take(8).filter(|(_, t)| *t > 0) {
        println!("VIDEOBENCH thread {name:?} {:.1}%", pct(*t));
    }
    let mut lat: Vec<f64> = s.latency.iter().map(|d| d.as_secs_f64() * 1000.0).collect();
    lat.sort_by(f64::total_cmp);
    let at = |q: f64| {
        lat.get(((lat.len() as f64 - 1.0) * q).round() as usize)
            .copied()
    };
    println!(
        "VIDEOBENCH frames published {} drawn {} ({:.1}/s)",
        s.published,
        s.drawn,
        s.drawn as f64 / secs
    );
    if let (Some(p50), Some(p95), Some(max)) = (at(0.5), at(0.95), lat.last().copied()) {
        let mean = lat.iter().sum::<f64>() / lat.len() as f64;
        println!(
            "VIDEOBENCH publish-to-draw ms mean {mean:.1} p50 {p50:.1} p95 {p95:.1} max {max:.1}"
        );
    }
    0
}

/// After the run: the test's checks or the bench's report; the exit
/// status.
pub fn finish(run: Run) -> i32 {
    match run {
        Run::Test(dir) => check(&dir),
        Run::Bench => report_bench(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_are_split_down_the_middle() {
        let v = halves(4, 1, RED, 0, BLUE);
        assert_eq!(&v[..4], &[255, 0, 0, 0]);
        assert_eq!(&v[4..8], &[255, 0, 0, 0]);
        assert_eq!(&v[8..12], &[0, 0, 255, 255]);
        assert_eq!(v.len(), 16);
    }

    #[test]
    fn stamps_read_back() {
        let (w, h) = (640u32, 360u32);
        let value = 0b1010_0000_1100_0101u64;
        let mut px = vec![128u8; (w * h * 4) as usize];
        for y in 0..h as usize / 2 {
            for x in (w as usize / 5)..(w as usize * 4 / 5) {
                let bit = ((x - w as usize / 5) * 16) / (w as usize * 3 / 5);
                let on = value >> bit & 1 == 1;
                let i = (y * w as usize + x) * 4;
                px[i..i + 3].fill(if on { 255 } else { 0 });
            }
        }
        assert_eq!(read_stamp(&px, w, h), Some(value));
        // Grey (no pattern): no stamp.
        assert_eq!(read_stamp(&vec![128; (w * h * 4) as usize], w, h), None);
    }

    #[test]
    fn rounded_corner_is_checked_only_with_a_gpu() {
        let corner = |rhi| {
            wants("1", rhi)
                .into_iter()
                .find(|w| w.0 == "rounded: corner")
                .map(|w| w.3)
        };
        assert_eq!(corner(true), Some(GREEN));
        assert_eq!(corner(false), Some(RED));
    }
}
