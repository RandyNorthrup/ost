// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The receive side of a meeting with many cameras, timed: N incoming
//! H.264 streams go through the real receive path (`VideoReceiver`: RTP
//! depacketizing, decoding, copying into YUV planes, publishing to
//! `frames`), each fed in real time at 30 fps by a sender thread.
//!
//! ```text
//! cargo run --release --features video --example receive_bench -- clip.y4m \
//!     [--streams 9] [--secs 20] [--size 720|360] [--kbps N] [--h264 file.h264]
//! ```
//!
//! The clip (I420 y4m, 1280x720) is encoded (scaled to 640x360 first
//! with `--size 360`) with the app's realtime encoder, repeated until its
//! loop holds 10 s or the run, so a picture's number comes again no
//! sooner; or `--h264` loads an Annex B stream instead (e.g. from
//! `ffmpeg -c:v libx264`; `clip.y4m` is then not needed). Its access units are packetized as a peer's would be
//! (`VideoPacketizer`: PACSI and prefix NAL units, FU-A) and pushed into
//! every receiver in a loop, the streams' starts staggered over one frame
//! interval.
//!
//! Reported: the process's CPU as a share of one core (what the receive
//! path costs, decoding plus the sender thread's copying), frames
//! published per stream per second, the latency from pushing an access
//! unit's last packet to its frame being published (median, p95, worst),
//! the frames not published and those later than one frame interval. A
//! clip's pictures carry their number (a row of blocks along the top left)
//! so each latency is its own access unit's even when pictures are dropped;
//! an `--h264` stream's can't, so its latencies are matched in order and
//! said not to be matched once a picture was dropped.
//! Drawing the tiles on the GPU is not part of it.
//!
//! Decoding on the GPU (VA-API) is opt-in: run with `OST_VAAPI_DECODE=1`
//! to measure it; without, OpenH264 decodes.

#[cfg(not(feature = "video"))]
fn main() {
    eprintln!("receive_bench needs --features video");
}

#[cfg(feature = "video")]
fn main() {
    bench::run();
}

#[cfg(feature = "video")]
mod bench {
    use std::io::{BufRead, BufReader, Read};
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use teams_cli::bench::{
        Pending, STAMP_MIN, latency_text, loop_copies, read_picture_number, stamp_fits,
        stamp_picture_number, unseen_line,
    };
    use teams_cli::calling::codec::H264Encoder;
    use teams_cli::calling::video::VideoPacketizer;
    use teams_cli::calling::webrtc_video::{VideoPacket, VideoReceiver};

    const FRAME_TICKS: u32 = 3000;

    /// One access unit, as RTP packets (headers parsed).
    type Au = Vec<VideoPacket>;

    struct Stream {
        /// Push times of access units not yet published, by their number.
        pending: Mutex<Pending<Instant>>,
        published: AtomicU64,
        lat_us: Mutex<Vec<u32>>,
    }

    /// The process's CPU time; None where /proc can't say (the report
    /// then says so rather than 0 %).
    fn cpu_seconds() -> Option<f64> {
        let s = std::fs::read_to_string("/proc/self/stat").ok()?;
        let rest = s.rsplit(')').next()?;
        let f: Vec<&str> = rest.split_whitespace().collect();
        // After the command name: state is field 0, utime 11, stime 12.
        let t = |i: usize| f.get(i).and_then(|v| v.parse::<f64>().ok());
        Some((t(11)? + t(12)?) / 100.0)
    }

    fn read_y4m(path: &str, half: bool) -> (u32, u32, Vec<Vec<u8>>) {
        let mut r = BufReader::new(std::fs::File::open(path).expect("open the clip"));
        let mut header = String::new();
        r.read_line(&mut header).unwrap();
        let field = |k: char| -> u32 {
            header
                .split_whitespace()
                .find(|t| t.starts_with(k))
                .and_then(|t| t[1..].parse().ok())
                .expect("y4m header")
        };
        let (w, h) = (field('W') as usize, field('H') as usize);
        let mut frames = Vec::new();
        loop {
            let mut tag = String::new();
            if r.read_line(&mut tag).unwrap() == 0 {
                break;
            }
            let mut f = vec![0u8; w * h * 3 / 2];
            if r.read_exact(&mut f).is_err() {
                break;
            }
            frames.push(if half { halve(&f, w, h) } else { f });
        }
        if half {
            ((w / 2) as u32, (h / 2) as u32, frames)
        } else {
            (w as u32, h as u32, frames)
        }
    }

    /// 2 x 2 box filter of an I420 frame.
    fn halve(f: &[u8], w: usize, h: usize) -> Vec<u8> {
        let (nw, nh) = (w / 2, h / 2);
        let mut out = Vec::with_capacity(nw * nh * 3 / 2);
        let plane = |src: &[u8], sw: usize, dw: usize, dh: usize, out: &mut Vec<u8>| {
            for y in 0..dh {
                for x in 0..dw {
                    let i = 2 * y * sw + 2 * x;
                    let s = src[i] as u32
                        + src[i + 1] as u32
                        + src[i + sw] as u32
                        + src[i + sw + 1] as u32;
                    out.push(((s + 2) / 4) as u8);
                }
            }
        };
        plane(&f[..w * h], w, nw, nh, &mut out);
        plane(
            &f[w * h..w * h + w * h / 4],
            w / 2,
            nw / 2,
            nh / 2,
            &mut out,
        );
        plane(&f[w * h + w * h / 4..], w / 2, nw / 2, nh / 2, &mut out);
        out
    }

    /// Split an Annex B stream into NAL units (start codes removed).
    fn split_nals(data: &[u8]) -> Vec<Vec<u8>> {
        let mut starts = Vec::new();
        let mut i = 0;
        while i + 3 <= data.len() {
            if data[i] == 0 && data[i + 1] == 0 && data[i + 2] == 1 {
                starts.push(i + 3);
                i += 3;
            } else {
                i += 1;
            }
        }
        let mut nals = Vec::new();
        for (k, &s) in starts.iter().enumerate() {
            let mut e = starts.get(k + 1).map_or(data.len(), |n| n - 3);
            while e > s && data[e - 1] == 0 {
                e -= 1;
            }
            if e > s {
                nals.push(data[s..e].to_vec());
            }
        }
        nals
    }

    /// Group NAL units into access units: a new one starts at a slice
    /// with first_mb_in_slice 0, or at a parameter set / SEI / delimiter
    /// following slices.
    fn group_aus(nals: Vec<Vec<u8>>) -> Vec<Vec<Vec<u8>>> {
        let mut aus: Vec<Vec<Vec<u8>>> = Vec::new();
        let mut has_vcl = false;
        for n in nals {
            let t = n[0] & 0x1f;
            let vcl = (1..=5).contains(&t);
            let starts = if vcl {
                has_vcl && n.get(1).is_some_and(|b| b & 0x80 != 0)
            } else {
                has_vcl && matches!(t, 6..=9)
            };
            if starts || aus.is_empty() {
                aus.push(Vec::new());
                has_vcl = false;
            }
            has_vcl |= vcl;
            aus.last_mut().unwrap().push(n);
        }
        aus
    }

    /// RTP packets of one loop of the access units, as a peer sends them.
    fn packetize(aus: &[Vec<Vec<u8>>]) -> Vec<Au> {
        let mut p = VideoPacketizer::new(0x1234);
        aus.iter()
            .map(|au| {
                p.packetize_frame(au)
                    .into_iter()
                    .map(|raw| VideoPacket {
                        marker: raw[1] & 0x80 != 0,
                        seq: u16::from_be_bytes([raw[2], raw[3]]),
                        timestamp: u32::from_be_bytes([raw[4], raw[5], raw[6], raw[7]]),
                        payload: raw[12..].to_vec(),
                        ssrc: 0,
                    })
                    .collect()
            })
            .collect()
    }

    pub fn run() {
        let args: Vec<String> = std::env::args().skip(1).collect();
        let opt = |name: &str| {
            args.iter()
                .position(|a| a == name)
                .and_then(|i| args.get(i + 1))
                .cloned()
        };
        let streams: usize = opt("--streams").and_then(|v| v.parse().ok()).unwrap_or(9);
        let secs: u64 = opt("--secs").and_then(|v| v.parse().ok()).unwrap_or(20);
        if secs == 0 {
            // (No run: every figure would be 0 or not a number.)
            eprintln!("receive_bench: --secs is at least 1");
            std::process::exit(2);
        }
        let size = opt("--size").unwrap_or_else(|| "720".into());
        let small = size == "360";
        let kbps: u32 = opt("--kbps")
            .and_then(|v| v.parse().ok())
            .unwrap_or(if small { 500 } else { 1500 });

        let aus: Vec<Vec<Vec<u8>>> = if let Some(f) = opt("--h264") {
            group_aus(split_nals(&std::fs::read(&f).expect("read the h264 file")))
        } else {
            let clip = args
                .iter()
                .find(|a| a.ends_with(".y4m"))
                .expect("usage: receive_bench clip.y4m [--streams N] [--secs S] [--size 720|360]");
            let (w, h, frames) = read_y4m(clip, small);
            // Each picture carries its number in the loop through the
            // encoder and decoder, so its latency is its own access unit's
            // (issue #739).
            if !stamp_fits(w as usize, h as usize) {
                // (Codex on #1018: a smaller picture carries no number, so
                // no picture would be matched.)
                eprintln!(
                    "receive_bench: the clip is {w}x{h} here; its pictures carry their number from {}x{} up",
                    STAMP_MIN.0, STAMP_MIN.1
                );
                std::process::exit(2);
            }
            // The loop is the clip over and over, each picture its own
            // number, for 10 s (or the run): a number comes again no sooner
            // (Codex on #1018: a short clip's lap was matched to another's).
            let copies = loop_copies(frames.len(), secs as usize * 30).unwrap_or_else(|e| {
                eprintln!("receive_bench: {e}");
                std::process::exit(2);
            });
            let mut enc =
                H264Encoder::new_realtime(w, h, 30.0, kbps, 60, u32::MAX).expect("encoder");
            eprintln!(
                "encoding {} frames ({} of the clip's {}) at {w}x{h}, {kbps} kbps ({})",
                frames.len() * copies,
                copies,
                frames.len(),
                if enc.is_hardware() { "GPU" } else { "OpenH264" }
            );
            let (wu, hu) = (w as usize, h as usize);
            let mut picture = Vec::new();
            (0..frames.len() * copies)
                .map(|i| {
                    picture.clone_from(&frames[i % frames.len()]);
                    stamp_picture_number(&mut picture[..wu * hu], wu, wu, hu, i as u16);
                    enc.encode(&picture).expect("encode")
                })
                .collect()
        };
        let one_loop = packetize(&aus);
        if one_loop.is_empty() {
            // (Nothing to send: every figure would be 0 or not a number.)
            eprintln!("receive_bench: the input has no pictures");
            std::process::exit(2);
        }
        let bytes: usize = one_loop.iter().flatten().map(|p| p.payload.len()).sum();
        let pkts: usize = one_loop.iter().map(Vec::len).sum();
        let kbps_real = bytes as f64 * 8.0 / (one_loop.len() as f64 / 30.0) / 1000.0;
        eprintln!(
            "{} access units, {pkts} packets, {kbps_real:.0} kbps; {streams} streams for {secs} s",
            one_loop.len()
        );
        let loop_pkts = pkts as u32;
        let loop_frames = one_loop.len() as u32;
        // (A clip's pictures are numbered; an --h264 stream's aren't.)
        let numbered = opt("--h264").is_none();
        let one_loop = Arc::new(one_loop);

        let state: Arc<Vec<Stream>> = Arc::new(
            (0..streams)
                .map(|_| Stream {
                    pending: Mutex::new(Pending::default()),
                    published: AtomicU64::new(0),
                    lat_us: Mutex::new(Vec::new()),
                })
                .collect(),
        );
        let st = state.clone();
        teams_cli::calling::frames::set_listener(move |key| {
            let Some(i) = key
                .strip_prefix("bench-")
                .and_then(|n| n.parse::<usize>().ok())
            else {
                return;
            };
            let Some(s) = st.get(i) else { return };
            let now = Instant::now();
            // (The key is cleared on drop, which notifies too: that has
            // no frame.)
            let Some(frame) = teams_cli::calling::frames::latest(key) else {
                return;
            };
            let kept = if numbered {
                let seen = frame.yuv().and_then(|yuv| {
                    let p = yuv.planes(frame.width, frame.height)?;
                    let (w, h) = (frame.width as usize, frame.height as usize);
                    read_picture_number(p.y, p.stride, w, h)
                });
                match seen {
                    Some(n) => s
                        .pending
                        .lock()
                        .unwrap()
                        .published(u64::from(n), u64::from(loop_frames)),
                    None => {
                        s.pending.lock().unwrap().published_unread();
                        None
                    }
                }
            } else {
                s.pending.lock().unwrap().published_oldest()
            };
            if let Some(t) = kept {
                s.lat_us
                    .lock()
                    .unwrap()
                    .push(u32::try_from(now.duration_since(t).as_micros()).unwrap_or(u32::MAX));
            }
            s.published.fetch_add(1, Ordering::Relaxed);
        });

        let receivers: Vec<VideoReceiver> = (0..streams)
            .map(|i| VideoReceiver::start(&format!("bench-{i}")))
            .collect();

        let interval = Duration::from_nanos(1_000_000_000 / 30);
        let begin = Instant::now();
        let cpu0 = cpu_seconds();
        let end = begin + Duration::from_secs(secs);
        let mut next: Vec<Instant> = (0..streams)
            .map(|i| begin + interval * i as u32 / streams as u32)
            .collect();
        let mut index = vec![0u64; streams];
        let mut pushed = vec![0u64; streams];
        loop {
            let (i, &due) = next.iter().enumerate().min_by_key(|(_, t)| **t).unwrap();
            if due >= end {
                break;
            }
            let now = Instant::now();
            if due > now {
                std::thread::sleep(due - now);
            }
            let n = index[i];
            let lap = (n / loop_frames as u64) as u32;
            let au = &one_loop[(n % loop_frames as u64) as usize];
            for p in au {
                if p.marker {
                    // (Numbered: a push a whole loop old is retired.)
                    let period = if numbered { u64::from(loop_frames) } else { 0 };
                    state[i]
                        .pending
                        .lock()
                        .unwrap()
                        .pushed(n, period, Instant::now());
                }
                receivers[i].push(VideoPacket {
                    ssrc: 0,
                    payload: p.payload.clone(),
                    marker: p.marker,
                    seq: p.seq.wrapping_add((lap.wrapping_mul(loop_pkts)) as u16),
                    timestamp: p
                        .timestamp
                        .wrapping_add(lap.wrapping_mul(loop_frames * FRAME_TICKS)),
                });
            }
            index[i] += 1;
            pushed[i] += 1;
            next[i] += interval;
        }
        let wall = begin.elapsed().as_secs_f64();
        let cpu = cpu_seconds().zip(cpu0).map(|(b, a)| b - a);
        std::thread::sleep(Duration::from_millis(300));

        let mut all: Vec<u32> = Vec::new();
        let (mut total_pub, mut total_pushed) = (0u64, 0u64);
        let (mut never, mut unread, mut unseen, mut unmatched) = (0u64, 0u64, 0u64, 0u64);
        for (i, s) in state.iter().enumerate() {
            total_pub += s.published.load(Ordering::Relaxed);
            total_pushed += pushed[i];
            let pending = s.pending.lock().unwrap();
            never += pending.never_published();
            unread += pending.unread();
            unseen += pending.unseen_for_a_loop();
            unmatched += pending.unmatched();
            drop(pending);
            all.extend(s.lat_us.lock().unwrap().iter());
        }
        let fps = total_pub as f64 / streams as f64 / wall;
        println!(
            "{streams} streams, {size}p, {kbps_real:.0} kbps each, {wall:.1} s: \
             {} | {fps:.1} fps/stream | {} | not published {} of {total_pushed}",
            cpu.map_or("CPU not measured".into(), |c| format!(
                "CPU {:.0}% of a core",
                c / wall * 100.0
            )),
            latency_text(&all, interval),
            if numbered {
                never
            } else {
                total_pushed.saturating_sub(total_pub)
            },
        );
        if numbered && unread > 0 {
            println!(
                "{unread} published pictures' numbers couldn't be read: their latency isn't counted"
            );
        }
        if !numbered && total_pub < total_pushed {
            // (An --h264 stream's pictures carry no number: matched in
            // order, every latency after a dropped picture is another's.)
            println!(
                "latency not matched: {} pictures weren't published, and --h264's pictures carry no number",
                total_pushed - total_pub
            );
        }
        if numbered && unmatched > 0 {
            println!(
                "{unmatched} published pictures matched no push waiting (shown over a loop late, or misread): \
                 their latency isn't counted, and their pushes count as not published"
            );
        }
        if numbered && let Some(line) = unseen_line(unseen, u64::from(loop_frames)) {
            println!("{line}");
        }
        drop(receivers);
    }
}
