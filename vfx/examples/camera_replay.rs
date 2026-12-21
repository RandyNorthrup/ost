// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The camera's effects pipeline on a recorded clip, in real time (a
//! debugging and tuning aid: only this crate is built, in seconds).
//!
//! Record a clip once (studio-range I420, as the app's camera path gives
//! the effects):
//!
//! ```text
//! ffmpeg -f v4l2 -input_format mjpeg -video_size 1280x720 -framerate 30 \
//!   -i /dev/video0 -t 10 -vf scale=out_range=tv -pix_fmt yuv420p clip.y4m
//! ```
//!
//! Then:
//!
//! ```text
//! cargo run --release -p ost-vfx --example camera_replay -- clip.y4m \
//!   [--bg none|blur|portrait|picture.ppm] [--denoise] [--out out.y4m] [--fast]
//! ffplay out.y4m
//! ```
//!
//! Frames go through `Processor::process` at the clip's frame rate (the
//! segmentation worker runs beside it, as in a call), unless `--fast`.
//! Printed: the time each frame took, the age of the mask it was cut out
//! with, and the model's time per mask (median, 95th percentile, worst).
//! A picture background is a PPM (`ffmpeg -i bg.jpeg bg.ppm`); without
//! one, `--bg` defaults to a gradient picture.
use ost_vfx::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

struct Y4m {
    r: BufReader<std::fs::File>,
    w: usize,
    h: usize,
    fps: f64,
    header: String,
}

impl Y4m {
    fn open(path: &str) -> Self {
        let mut r = BufReader::new(std::fs::File::open(path).expect("open the clip"));
        let mut header = String::new();
        r.read_line(&mut header).expect("read the header");
        assert!(header.starts_with("YUV4MPEG2"), "not a Y4M file");
        let (mut w, mut h, mut fps) = (0, 0, 30.0);
        for f in header.split_whitespace().skip(1) {
            let (k, v) = f.split_at(1);
            match k {
                "W" => w = v.parse().unwrap(),
                "H" => h = v.parse().unwrap(),
                "F" => {
                    let (n, d) = v.split_once(':').unwrap();
                    fps = n.parse::<f64>().unwrap() / d.parse::<f64>().unwrap();
                }
                "C" => assert!(v.starts_with("420"), "4:2:0 only (got C{v})"),
                _ => {}
            }
        }
        Self {
            r,
            w,
            h,
            fps,
            header,
        }
    }

    fn next(&mut self) -> Option<Vec<u8>> {
        let mut line = String::new();
        if self.r.read_line(&mut line).ok()? == 0 || !line.starts_with("FRAME") {
            return None;
        }
        let mut f = vec![0u8; self.w * self.h + 2 * (self.w / 2) * (self.h / 2)];
        self.r.read_exact(&mut f).ok()?;
        Some(f)
    }
}

fn read_ppm(path: &str) -> Picture {
    let b = std::fs::read(path).expect("read the picture");
    let mut fields = Vec::new();
    let mut i = 0;
    while fields.len() < 4 {
        while b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b[i] == b'#' {
            while b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        let s = i;
        while !b[i].is_ascii_whitespace() {
            i += 1;
        }
        fields.push(String::from_utf8_lossy(&b[s..i]).to_string());
    }
    assert_eq!(fields[0], "P6", "a binary PPM (P6)");
    assert_eq!(fields[3], "255", "8 bits a channel");
    let (w, h): (u32, u32) = (fields[1].parse().unwrap(), fields[2].parse().unwrap());
    let rgba: Vec<u8> = b[i + 1..][..(w * h * 3) as usize]
        .chunks(3)
        .flat_map(|p| [p[0], p[1], p[2], 255])
        .collect();
    Picture::from_rgba(w, h, &rgba)
}

fn gradient() -> Picture {
    let rgba: Vec<u8> = (0..400 * 300)
        .flat_map(|i| {
            [
                (i % 400 * 255 / 400) as u8,
                120,
                (i / 400 * 255 / 300) as u8,
                255,
            ]
        })
        .collect();
    Picture::from_rgba(400, 300, &rgba)
}

/// Median, 95th percentile and worst, in ms.
fn summary(name: &str, v: &mut [f64]) {
    if v.is_empty() {
        println!("{name:>12}: -");
        return;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let at = |q: f64| v[((v.len() - 1) as f64 * q).round() as usize];
    println!(
        "{name:>12}: median {:6.1} ms   p95 {:6.1} ms   worst {:6.1} ms   (n={})",
        at(0.5),
        at(0.95),
        v[v.len() - 1],
        v.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let clip = args
        .first()
        .expect("usage: camera_replay clip.y4m [options]");
    let opt = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let flag = |name: &str| args.iter().any(|a| a == name);
    let background = match opt("--bg").as_deref() {
        Some("none") => Background::None,
        Some("blur") => Background::Blur(Blur::Standard),
        Some("portrait") => Background::Blur(Blur::Portrait),
        Some(path) => Background::Picture(Arc::new(read_ppm(path))),
        None => Background::Picture(Arc::new(gradient())),
    };
    set(Settings {
        background,
        denoise: flag("--denoise"),
        ..Settings::default()
    });

    let mut input = Y4m::open(clip);
    let (w, h) = (input.w, input.h);
    let mut out = opt("--out").map(|p| {
        let mut f = std::io::BufWriter::new(std::fs::File::create(p).expect("create --out"));
        f.write_all(input.header.as_bytes()).unwrap();
        f
    });
    let period = Duration::from_secs_f64(1.0 / input.fps);
    let realtime = !flag("--fast");
    println!(
        "{w}x{h} at {:.0} fps{}",
        input.fps,
        if realtime {
            ", in real time"
        } else {
            ", as fast as it goes"
        }
    );

    let mut p = Processor::new();
    let mut last_segment = None;
    let (mut took, mut age, mut seg) = (Vec::new(), Vec::new(), Vec::new());
    let mut steps: [Vec<f64>; 4] = Default::default();
    let (mut over, mut n) = (0, 0);
    let start = Instant::now();
    while let Some(mut frame) = input.next() {
        if realtime {
            let due = start + period * n;
            if let Some(wait) = due.checked_duration_since(Instant::now()) {
                std::thread::sleep(wait);
            }
        }
        let t = Instant::now();
        p.process(w as u32, h as u32, &mut frame);
        let dt = t.elapsed();
        if dt > period {
            over += 1;
        }
        took.push(dt.as_secs_f64() * 1000.0);
        let s = p.stats();
        if let Some(a) = s.mask_age {
            age.push(a.as_secs_f64() * 1000.0);
            // Once a mask: a mask is used for every frame until the next.
            if last_segment != Some(s.segment) {
                last_segment = Some(s.segment);
                seg.push(s.segment.as_secs_f64() * 1000.0);
            }
            for (v, d) in steps
                .iter_mut()
                .zip([s.denoise, s.input, s.wait, s.effects])
            {
                v.push(d.as_secs_f64() * 1000.0);
            }
        }
        if let Some(o) = out.as_mut() {
            o.write_all(b"FRAME\n").unwrap();
            o.write_all(&frame).unwrap();
        }
        n += 1;
    }
    let ms = period.as_secs_f64() * 1000.0;
    println!("{n} frames; {over} took longer than a frame ({ms:.1} ms)");
    summary("per frame", &mut took);
    summary("mask age", &mut age);
    summary("model per mask", &mut seg);
    for (name, v) in ["denoise", "input", "wait", "effects"]
        .iter()
        .zip(steps.iter_mut())
    {
        summary(name, v);
    }
    let a = {
        age.sort_by(|a, b| a.partial_cmp(b).unwrap());
        age.get(age.len() / 2).copied().unwrap_or(0.0)
    };
    println!("the mask is about {:.1} frames behind (median)", a / ms);
}
