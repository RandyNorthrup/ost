// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The camera's own steps on a recorded clip, timed (a tuning aid): MJPEG
//! to I420 as a USB camera's frames are read, and H.264 encoding as a
//! call sends them.
//!
//! ```text
//! ffmpeg -i clip.y4m -c:v mjpeg -q:v 4 -f mjpeg clip.mjpeg
//! cargo run --release --features video --example camera_bench -- clip.y4m [clip.mjpeg] [kbps]
//! ```
//!
//! The effects in between are timed by ost-vfx's `camera_replay`.

#[cfg(not(feature = "video"))]
fn main() {
    eprintln!("camera_bench needs --features video");
}

#[cfg(feature = "video")]
fn main() {
    use std::io::{BufRead, BufReader, Read};
    use std::time::Instant;
    use teams_cli::calling::{codec::H264Encoder, pixfmt};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let clip = args
        .first()
        .expect("usage: camera_bench clip.y4m [clip.mjpeg] [kbps]");
    let kbps: u32 = args.get(2).and_then(|k| k.parse().ok()).unwrap_or(1500);

    // The raw clip's frames.
    let mut r = BufReader::new(std::fs::File::open(clip).expect("open the clip"));
    let mut header = String::new();
    r.read_line(&mut header).unwrap();
    let field = |k: char| -> u32 {
        header
            .split_whitespace()
            .find_map(|f| f.strip_prefix(k).and_then(|v| v.parse().ok()))
            .expect("a Y4M header with W and H")
    };
    let (w, h) = (field('W'), field('H'));
    let len = (w * h + 2 * (w / 2) * (h / 2)) as usize;
    let mut frames = Vec::new();
    loop {
        let mut line = String::new();
        if r.read_line(&mut line).unwrap_or(0) == 0 || !line.starts_with("FRAME") {
            break;
        }
        let mut f = vec![0u8; len];
        if r.read_exact(&mut f).is_err() {
            break;
        }
        frames.push(f);
    }
    println!("{} frames of {w}x{h}", frames.len());

    let summary = |name: &str, mut v: Vec<f64>| {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
        println!(
            "{name:>14}: median {:6.2} ms   p95 {:6.2} ms   worst {:6.2} ms",
            at(0.5),
            at(0.95),
            v[v.len() - 1]
        );
    };

    // MJPEG, as the camera sends it.
    if let Some(mjpeg) = args.get(1).filter(|a| a.ends_with(".mjpeg")) {
        let bytes = std::fs::read(mjpeg).expect("read the MJPEG stream");
        let mut jpegs = Vec::new();
        let mut start = None;
        for i in 0..bytes.len().saturating_sub(1) {
            match (bytes[i], bytes[i + 1]) {
                (0xFF, 0xD8) if start.is_none() => start = Some(i),
                (0xFF, 0xD9) => {
                    if let Some(s) = start.take() {
                        jpegs.push(&bytes[s..i + 2]);
                    }
                }
                _ => {}
            }
        }
        let mut times = Vec::new();
        for j in &jpegs {
            let t = Instant::now();
            let planes = [pixfmt::Plane { data: j, stride: 0 }];
            let out = pixfmt::to_i420(pixfmt::PixelFormat::Mjpg, w, h, &planes);
            times.push(t.elapsed().as_secs_f64() * 1000.0);
            assert!(out.is_some(), "an MJPEG frame didn't decode");
        }
        summary("MJPEG to I420", times);
    }

    // H.264 as a call sends it.
    let mut enc = H264Encoder::new_realtime(w, h, 30.0, kbps, 60).expect("encoder");
    let (mut times, mut bytes) = (Vec::new(), 0usize);
    for f in &frames {
        let t = Instant::now();
        let nals = enc.encode(f).expect("encode");
        times.push(t.elapsed().as_secs_f64() * 1000.0);
        bytes += nals.iter().map(|n| n.len()).sum::<usize>();
    }
    let secs = frames.len() as f64 / 30.0;
    summary("H.264 encode", times);
    println!(
        "  at {kbps} kbit/s asked: {:.0} kbit/s made",
        bytes as f64 * 8.0 / secs / 1000.0
    );
}
