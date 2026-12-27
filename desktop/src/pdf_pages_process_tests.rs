// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The PDF preview's process (pdf_child.rs) and OST's side of it
//! (pdf_pages.rs), TASK-1284. The PDFs are written here, by hand.

use super::*;
use crate::pdf_child::{self, CHILD_FLAG};
use crate::pdf_protocol::{MAX_PIXELS, fit};

/// Makes the process misbehave: "hog", "spin", "alone" or "probe".
const MODE: &str = "OST_PDF_TEST_CHILD";

// This test binary is what `command()` starts in a test. As ost-desktop's
// main does, a constructor hands it to the child before anything else runs
// (see ka_sandbox.rs, TASK-0419).
// SAFETY (link_section): .init_array holds pointers to `extern "C" fn()`
// constructors, which is this static's type; the loader calls it once,
// before main, on the only thread.
#[used]
#[unsafe(link_section = ".init_array")]
static CHILD: extern "C" fn() = child;

extern "C" fn child() {
    if std::env::args_os().nth(1).as_deref() != Some(CHILD_FLAG.as_ref()) {
        return;
    }
    match std::env::var(MODE) {
        Err(_) => pdf_child::child_main(),
        Ok(mode) => pdf_child::child_main_with(&mut Bad(mode)),
    }
}

/// Three pages, all fine but the second, which misbehaves ("alone": it's the
/// only one).
struct Bad(String);

impl pdf_child::Document for Bad {
    fn count(&mut self) -> u32 {
        match self.0.as_str() {
            "probe" => 1 + escapes(),
            "alone" => 1,
            _ => 3,
        }
    }
    fn size(&mut self, page: u32) -> Option<(i32, i32)> {
        let more = match self.0.as_str() {
            "alone" => false,
            _ if page != 1 => true,
            // (Only asks for it: no machine runs out of memory if it gets it.)
            "hog" => Vec::<u8>::new().try_reserve_exact(2 << 30).is_ok(),
            // Ends by itself, long after its time.
            "spin" => {
                let start = Instant::now();
                while start.elapsed() < Duration::from_secs(20) {
                    std::hint::spin_loop();
                }
                true
            }
            _ => false,
        };
        if !more {
            // SAFETY: only ends the process.
            unsafe { libc::_exit(9) }
        }
        Some((10, 10))
    }
    fn draw(&mut self, _: u32, _: u32, _: &mut [u8]) -> bool {
        true
    }
}

/// What the process can still do and shouldn't, a bit for each.
fn escapes() -> u32 {
    let opens = |path: &std::ffi::CStr, flags: i32| {
        // SAFETY: a NUL-terminated path; the process ends soon.
        unsafe { libc::open(path.as_ptr(), flags, 0o600) >= 0 }
    };
    let args = [c"true".as_ptr(), std::ptr::null()];
    // SAFETY: calls with integers, null or live pointers; where one works
    // the test fails.
    let (socket, exec, fork, code) = unsafe {
        (
            libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) >= 0,
            libc::execv(c"/bin/true".as_ptr(), args.as_ptr()) >= 0,
            libc::fork() >= 0,
            libc::mmap(
                std::ptr::null_mut(),
                4096,
                libc::PROT_READ | libc::PROT_EXEC,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            ) != libc::MAP_FAILED,
        )
    };
    let known = ["LD_LIBRARY_PATH", "QT_PLUGIN_PATH", "QT_NO_GLIB", MODE];
    [
        socket,
        exec,
        fork,
        code,
        opens(c"/etc/passwd", libc::O_RDONLY),
        opens(c"/proc/self/environ", libc::O_RDONLY),
        opens(c"/tmp/ost-pdf-escape", libc::O_WRONLY | libc::O_CREAT),
        opens(c"/usr/share", libc::O_WRONLY | libc::O_TMPFILE),
        std::env::vars_os().any(|(k, _)| !known.iter().any(|n| k == *n)),
        // (With a call the filter lets through.)
        (3..64).any(|fd| {
            let mut about = std::mem::MaybeUninit::<libc::stat>::uninit();
            // SAFETY: fstat fills the live struct, or fails.
            unsafe { libc::fstat(fd, about.as_mut_ptr()) == 0 }
        }),
    ]
    .iter()
    .enumerate()
    .fold(0, |bits, (i, escaped)| bits | u32::from(*escaped) << i)
}

/// What a page's image loader heard.
struct Heard {
    to: mpsc::Sender<Option<(u32, u32, Vec<u8>)>>,
    wanted: bool,
    told: std::cell::Cell<bool>,
}

impl Waiting for Heard {
    fn wanted(&self) -> bool {
        self.wanted
    }
    fn picture(&self, p: &Picture) {
        self.told.set(true);
        let _ = self.to.send(Some((p.width, p.height, p.pixels.clone())));
    }
}

impl Drop for Heard {
    fn drop(&mut self) {
        if !self.told.get() {
            let _ = self.to.send(None);
        }
    }
}

type Seen = (Vec<Option<u32>>, Vec<Option<(u32, u32, Vec<u8>)>>);

/// A document from start to end: what was said of it, and of each page of
/// `asks` (its index and width), in order.
fn show(pdf: &[u8], mode: Option<&'static str>, time: Duration, asks: &[(u32, u32)]) -> Seen {
    let dir = tempfile();
    let path = dir.join("a.pdf");
    std::fs::write(&path, pdf).unwrap();
    let (send, receive) = mpsc::channel();
    let (to, heard) = mpsc::channel();
    // (The newest is drawn first.)
    for (page, width) in asks.iter().rev() {
        let waiting = Box::new(Heard {
            to: to.clone(),
            wanted: *width > 0,
            told: false.into(),
        });
        let (page, width) = (*page, *width);
        assert!(
            send.send(Ask {
                page,
                width,
                waiting
            })
            .is_ok()
        );
    }
    drop((send, to));
    let said = std::cell::RefCell::default();
    let start = || {
        let mut c = command();
        if let Some(mode) = mode {
            c.env(MODE, mode);
        }
        c
    };
    let opened = |count| std::cell::RefCell::<Vec<_>>::borrow_mut(&said).push(count);
    work(&path, &Shared::default(), &start, time, &receive, &opened);
    drop(receive);
    let _ = std::fs::remove_dir_all(dir);
    (said.into_inner(), heard.iter().collect())
}

fn tempfile() -> std::path::PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("ost-pdf-pages-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A PDF (ISO 32000-1, 7.5) with a page for each size, painted by `paint`
/// (its content stream), and one picture, /I, of `jpx` bytes that says it is
/// `side` pixels square.
fn pdf(pages: &[(u32, u32)], paint: &str, side: u32, jpx: &[u8]) -> Vec<u8> {
    let kids: String = (0..pages.len())
        .map(|i| format!("{} 0 R ", i + 5))
        .collect();
    let stream = |dict: String, data: &[u8]| {
        let mut o = format!("<<{dict}/Length {}>>stream\n", data.len()).into_bytes();
        o.extend_from_slice(data);
        o.extend_from_slice(b"\nendstream");
        o
    };
    let mut objects = vec![
        b"<</Type/Catalog/Pages 2 0 R>>".to_vec(),
        format!("<</Type/Pages/Kids[{kids}]/Count {}>>", pages.len()).into_bytes(),
        stream(String::new(), paint.as_bytes()),
        stream(
            format!(
                "/Type/XObject/Subtype/Image/Width {side}/Height {side}/ColorSpace/DeviceGray/BitsPerComponent 8/Filter/JPXDecode"
            ),
            jpx,
        ),
    ];
    objects.extend(pages.iter().map(|(w, h)| {
        format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 {w} {h}]/Contents 3 0 R/Resources<</XObject<</I 4 0 R>>/Font<</F<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>>>>>>>").into_bytes()
    }));
    let mut out = b"%PDF-1.5\n".to_vec();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for (i, object) in objects.iter().enumerate() {
        table += &format!("{:010} 00000 n \n", out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let at = out.len();
    let size = objects.len() + 1;
    out.extend_from_slice(
        format!("{table}trailer\n<</Size {size}/Root 1 0 R>>\nstartxref\n{at}\n%%EOF\n").as_bytes(),
    );
    out
}

/// A JPEG 2000 codestream (ISO 15444-1, Annex A) that says it is one grey
/// picture, `side` pixels square, in one tile, and has next to no data: its
/// packets are empty.
fn jpx(side: u32) -> Vec<u8> {
    let mut o = vec![0xFF, 0x4F, 0xFF, 0x51, 0, 41, 0, 0];
    for v in [side, side, 0, 0, side, side, 0, 0] {
        o.extend_from_slice(&v.to_be_bytes());
    }
    o.extend_from_slice(&[0, 1, 7, 1, 1]);
    // COD: one layer, no decomposition, 64 x 64 blocks, the 5-3 filter.
    o.extend_from_slice(&[0xFF, 0x52, 0, 12, 0, 0, 0, 1, 0, 0, 4, 4, 0, 1]);
    // QCD: no quantization, two guard bits.
    o.extend_from_slice(&[0xFF, 0x5C, 0, 4, 0x40, 0x40]);
    // The tile: SOT (its length: 12 + 2 + 16), SOD, 16 empty packets, EOC.
    o.extend_from_slice(&[0xFF, 0x90, 0, 10, 0, 0, 0, 0, 0, 30, 0, 1, 0xFF, 0x93]);
    o.extend_from_slice(&[0; 16]);
    o.extend_from_slice(&[0xFF, 0xD9]);
    o
}

const RED: &str = "1 0 0 rg 0 0 9999999 9999999 re f";
/// Red in premultiplied ARGB32, as it lies in memory.
const RED_PIXEL: [u8; 4] = [0, 0, 255, 255];
const LONG: Duration = Duration::from_secs(60);

#[test]
fn a_documents_pages_are_drawn_at_the_width_asked_for() {
    let sizes = [(595, 842), (2384, 3370), (300, 150)];
    let (said, pages) = show(
        &pdf(&sizes, RED, 8, &jpx(8)),
        None,
        LONG,
        &[(0, 1636), (2, 100), (1, 1636), (3, 100), (0, 0), (0, 50)],
    );
    assert_eq!(said, [Some(3)]);
    let size = |i: usize| pages[i].as_ref().map(|(w, h, _)| (*w, *h));
    assert_eq!(size(0), Some((1636, 2315)));
    assert_eq!(size(1), Some((100, 50)));
    assert_eq!(size(2), Some((1636, 2313)));
    // There is no fourth page; the next was scrolled past.
    assert_eq!((size(3), size(4)), (None, None));
    assert_eq!(size(5), Some((50, 71)));
    for (_, _, pixels) in pages.iter().flatten() {
        assert!(pixels.chunks(4).all(|p| p == RED_PIXEL));
    }
}

#[test]
fn text_without_its_font_and_a_jpeg_2000_picture_are_drawn() {
    let jpx = jpx(8);
    let paint = "BT /F 40 Tf 5 60 Td(OST)Tj ET q 50 0 0 50 0 0 cm /I Do Q";
    let (_, pages) = show(&pdf(&[(100, 100)], paint, 8, &jpx), None, LONG, &[(0, 100)]);
    let (w, _, pixels) = pages[0].as_ref().unwrap();
    let ink = |rows: std::ops::Range<usize>| {
        pixels[rows.start * *w as usize * 4..rows.end * *w as usize * 4]
            .chunks(4)
            .filter(|p| p[3] != 0)
            .count()
    };
    assert!(ink(0..45) > 100, "the text: {}", ink(0..45));
    assert!(ink(50..100) >= 2400, "the picture: {}", ink(50..100));
}

#[test]
fn a_page_of_enormous_size_is_drawn_smaller() {
    // 1,636 pixels wide, the first would be 16 million high.
    let (said, pages) = show(
        &pdf(
            &[(10, 100_000), (2_000_000, 1000), (100, 100)],
            RED,
            8,
            &jpx(8),
        ),
        None,
        LONG,
        &[(0, 1636), (1, 1636), (2, 10)],
    );
    assert_eq!(said, [Some(3)]);
    let size = |i: usize| pages[i].as_ref().map(|(w, h, _)| (*w, *h));
    assert_eq!(size(0), fit((10, 100_000), 1636));
    assert!(size(0).is_some_and(|(w, h)| w * h <= MAX_PIXELS));
    assert_eq!(size(1), Some((1636, 1)));
    assert_eq!(size(2), Some((10, 10)));
}

#[test]
fn a_jpeg_2000_picture_that_says_its_enormous_costs_its_page_at_most() {
    let side = 60_000;
    let paint = "q 100 0 0 100 0 0 cm /I Do Q";
    let bomb = pdf(&[(100, 100), (100, 100)], paint, side, &jpx(side));
    let (said, pages) = show(&bomb, None, LONG, &[(0, 100), (1, 100)]);
    assert_eq!(said.first(), Some(&Some(2)));
    // Whether PDFium gives the picture up (an empty page) or its process
    // ends, both pages were answered and nothing was drawn of it.
    assert_eq!(pages.len(), 2);
    for (_, _, pixels) in pages.iter().flatten() {
        assert!(pixels.iter().all(|b| *b == 0));
    }
}

#[test]
fn a_page_that_takes_too_much_memory_isnt_drawn_and_the_others_are() {
    let (said, pages) = show(
        b"",
        Some("hog"),
        LONG,
        &[(0, 10), (1, 10), (2, 10), (1, 10)],
    );
    assert_eq!(said, [Some(3)]);
    let drawn: Vec<bool> = pages.iter().map(Option::is_some).collect();
    assert_eq!(drawn, [true, false, true, false]);
}

#[test]
fn a_page_that_takes_too_long_isnt_drawn_and_the_others_are() {
    let time = Duration::from_secs(4);
    let (said, pages) = show(
        b"",
        Some("spin"),
        time,
        &[(1, 10), (0, 10), (1, 10), (2, 10)],
    );
    assert_eq!(said, [Some(3)]);
    let drawn: Vec<bool> = pages.iter().map(Option::is_some).collect();
    assert_eq!(drawn, [false, true, false, true]);
}

#[test]
fn a_document_none_of_whose_pages_can_be_drawn_has_no_preview() {
    let (said, pages) = show(b"", Some("alone"), LONG, &[(0, 10), (0, 10)]);
    assert_eq!(said, [Some(1), None]);
    assert_eq!(pages, [None, None]);
}

#[test]
fn a_document_that_cant_be_read_has_no_pages() {
    let whole = pdf(&[(100, 100)], RED, 8, &jpx(8));
    // One with a password (7.6.3): /U isn't what an empty one makes.
    let lock = format!(
        "/ID[<00><00>]/Encrypt<</Filter/Standard/V 1/R 2/P -4/O({0})/U({0})>>",
        "x".repeat(32)
    );
    let at = whole.windows(6).rposition(|w| w == b"/Root ").unwrap();
    let locked = [&whole[..at], lock.as_bytes(), &whole[at..]].concat();
    for unreadable in [&b""[..], b"not a PDF", &whole[..60], &locked[..]] {
        assert_eq!(
            show(unreadable, None, LONG, &[(0, 10)]),
            (vec![Some(0)], vec![None])
        );
    }
    let said = std::cell::Cell::new(None);
    let (_send, asks) = mpsc::channel();
    let gone = std::path::Path::new("/nonexistent/a.pdf");
    let never = || panic!("a process was started for it");
    let opened = |c| said.set(Some(c));
    work(gone, &Shared::default(), &never, LONG, &asks, &opened);
    assert_eq!(said.get(), Some(Some(0)));
}

#[test]
fn a_process_that_cant_start_is_no_preview() {
    let dir = tempfile();
    std::fs::write(dir.join("a.pdf"), b"%PDF").unwrap();
    let said = std::cell::Cell::new(None);
    let (_send, asks) = mpsc::channel();
    let missing = || Command::new("/nonexistent/ost-desktop");
    work(
        &dir.join("a.pdf"),
        &Shared::default(),
        &missing,
        LONG,
        &asks,
        &|c| said.set(Some(c)),
    );
    let _ = std::fs::remove_dir_all(dir);
    assert_eq!(said.get(), Some(None));
}

#[test]
fn the_process_can_open_connect_and_start_nothing() {
    // One page, and one more for each thing it could do.
    assert_eq!(show(b"", Some("probe"), LONG, &[]).0, [Some(1)]);
}

#[test]
fn closing_ends_a_process_that_is_busy() {
    let dir = tempfile();
    std::fs::write(dir.join("a.pdf"), b"").unwrap();
    let shared = Shared::default();
    let (send, asks) = mpsc::channel();
    let (to, heard) = mpsc::channel();
    let waiting = Box::new(Heard {
        to,
        wanted: true,
        told: false.into(),
    });
    assert!(
        send.send(Ask {
            page: 1,
            width: 10,
            waiting
        })
        .is_ok()
    );
    let spin = || {
        let mut c = command();
        c.env(MODE, "spin");
        c
    };
    std::thread::scope(|s| {
        let (tell, opened) = mpsc::channel();
        let path = dir.join("a.pdf");
        let (shared, spin) = (&shared, &spin);
        let worker = s.spawn(move || {
            work(&path, shared, spin, LONG, &asks, &move |c| {
                let _ = tell.send(c);
            });
        });
        assert_eq!(opened.recv(), Ok(Some(3)));
        let pid = lock(&shared.child).as_ref().unwrap().id();
        // (As Document's drop does.)
        drop(send);
        shared.close();
        // The worker waited for it, so it's gone, and says nothing more.
        worker.join().unwrap();
        assert!(!std::path::Path::new(&format!("/proc/{pid}")).exists());
        assert!(opened.recv().is_err());
    });
    assert_eq!(heard.iter().collect::<Vec<_>>(), [None]);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_process_ends_with_what_started_it() {
    use std::os::unix::process::ExitStatusExt;
    let dir = tempfile();
    std::fs::write(dir.join("a.pdf"), pdf(&[(9, 9)], RED, 8, &jpx(8))).unwrap();
    let (mut ours, theirs) = UnixStream::pair().unwrap();
    let file = File::open(dir.join("a.pdf")).unwrap();
    let mut child = std::thread::spawn(move || {
        let mut c = command();
        c.stdin(file).stdout(OwnedFd::from(theirs));
        let child = c.stderr(Stdio::null()).spawn().unwrap();
        assert_eq!(read_opened(&mut ours, LONG).unwrap(), Opened::Pages(1));
        // (The socket stays open: only the thread ends.)
        (child, ours)
    })
    .join()
    .unwrap();
    assert_eq!(child.0.wait().unwrap().signal(), Some(libc::SIGKILL));
    let _ = std::fs::remove_dir_all(dir);
}
