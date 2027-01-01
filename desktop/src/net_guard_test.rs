// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `--net-guard-test=<dir>` (test-harness builds, TASK-0583): rich text
//! with remote and local pictures, offscreen, against src/netguard.cpp's
//! guards. Texts, a TextEdit and a Markdown text show `<img>`s, a CSS
//! `background-image` and a table `background` that name a local server
//! (by address, over http and https), another host and a file outside
//! OST's folders (directly and through a link from inside the cache);
//! XMLHttpRequests and Images ask the server too, also with Qt's schemes
//! that connect (preconnect-https), and one of Teams' own hosts. The run passes when the
//! server saw no connection, the guards refused the requests and files,
//! the picture in OST's cache showed at its size and the others didn't.
//!
//! TASK-0651: rich text's refused http(s) pictures must be answered by the
//! guard itself, never started as downloads (Qt's Text crashed when the
//! first of a document's several downloads failed first). The run counts
//! them apart from the network manager's refusals, and a stress of many
//! Texts re-set with refused pictures runs alongside.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

unsafe extern "C" {
    fn ost_net_guard_counts(requests: *mut u64, pictures: *mut u64, files: *mut u64);
}

/// The stress: this many rich Texts, each given this many texts with
/// three refused pictures.
const STRESS_TEXTS: usize = 16;
const STRESS_ROUNDS: usize = 60;
/// Rich text's refused http(s) pictures outside the stress: the Texts'
/// three `<img>`s, a background and a table's, and the TextEdit's.
const PICTURES: u64 = 6;
/// The requests that are the network guard's to refuse: five
/// XMLHttpRequests and two Images.
const REQUESTS: u64 = 7;

/// The test picture's size: shown, a Text is this wide.
const W: u32 = 40;
const H: u32 = 30;

pub struct Run {
    /// The QML to load (qml/NetGuardTest.qml's text, made here).
    pub qml: String,
    hits: Arc<AtomicUsize>,
}

fn png() -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut e = png::Encoder::new(&mut out, W, H);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        let mut w = e.write_header().expect("png header");
        w.write_image_data(&[0x40u8; (W * H * 4) as usize])
            .expect("png data");
    }
    out
}

fn file_url(p: &Path) -> String {
    format!("file://{}", p.display())
}

/// Starts the run if `args` ask for it: the pictures, the server.
pub fn start(args: &[String]) -> Option<Run> {
    let dir = args
        .iter()
        .find_map(|a| a.strip_prefix("--net-guard-test="))?;
    let outside = PathBuf::from(dir);
    std::fs::create_dir_all(&outside).ok()?;
    let inside = crate::backend::cache_base().join("net-guard-test");
    std::fs::create_dir_all(&inside).ok()?;
    let picture = png();
    let (in_png, out_png, link) = (
        inside.join("in.png"),
        outside.join("out.png"),
        inside.join("link.png"),
    );
    std::fs::write(&in_png, &picture).ok()?;
    std::fs::write(&out_png, &picture).ok()?;
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&out_png, &link).ok()?;
    let server = std::net::TcpListener::bind("127.0.0.1:0").ok()?;
    let port = server.local_addr().ok()?.port();
    let hits = Arc::new(AtomicUsize::new(0));
    let seen = hits.clone();
    std::thread::spawn(move || {
        for mut s in server.incoming().flatten() {
            seen.fetch_add(1, Ordering::SeqCst);
            let _ = s.set_read_timeout(Some(std::time::Duration::from_millis(500)));
            let _ = s.read(&mut [0u8; 4096]);
            let _ = write!(
                s,
                "HTTP/1.1 200 OK\r\ncontent-type: image/png\r\ncontent-length: {}\r\n\r\n",
                picture.len()
            );
            let _ = s.write_all(&picture);
        }
    });
    let qml = include_str!("net_guard_test.qml")
        .replace("%PORT%", &port.to_string())
        .replace("%IN%", &file_url(&in_png))
        .replace("%OUT%", &file_url(&out_png))
        .replace("%LINK%", &file_url(&link))
        .replace("%ROUNDS%", &STRESS_ROUNDS.to_string())
        .replace("%TEXTS%", &STRESS_TEXTS.to_string());
    Some(Run { qml, hits })
}

/// After the run: the checks, NETGUARD lines on stdout, and the exit
/// status (the QML's own, else 0 only when every check passed).
pub fn finish(run: Run, qml_status: i32) -> i32 {
    let (mut requests, mut pictures, mut files) = (0u64, 0u64, 0u64);
    // SAFETY: three locals the call writes once each.
    unsafe { ost_net_guard_counts(&mut requests, &mut pictures, &mut files) };
    let hits = run.hits.load(Ordering::SeqCst);
    println!(
        "NETGUARD qml-status={qml_status} server-connections={hits} refused-requests={requests} refused-pictures={pictures} refused-files={files}"
    );
    // (The XMLHttpRequests and Images are the network manager's to refuse;
    // rich text's pictures the rich-text guard's, the stress's three per
    // text included.)
    let stress = (STRESS_TEXTS * STRESS_ROUNDS * 3) as u64;
    let ok = qml_status == 0
        && hits == 0
        && requests >= REQUESTS
        && pictures >= PICTURES + stress
        && files >= 4;
    println!("NETGUARD {}", if ok { "PASS" } else { "FAIL" });
    if ok { 0 } else { 1 }
}
