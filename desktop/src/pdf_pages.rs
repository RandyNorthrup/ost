// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! `PdfPages`: a PDF for the file preview (PreviewBody.qml), its pages drawn
//! by a process of its own (pdf_child.rs, TASK-1284). A worker thread for
//! each document starts that process, hands it the open file, asks it for
//! one page at a time and gives the pictures to Qt's image loader
//! ("image://pdfpage/<document>/<page>", src/pdfpages.cpp), which never
//! waits for it.
//!
//! Every byte from the process is untrusted: an answer's size is checked
//! before anything is allocated for it, and it has a time limit. A page that
//! ends the process, passes the limit or gets an answer that makes no sense
//! counts as one that can't be drawn and is never asked for again; the next
//! page gets a new process, a few times at most.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        /// The PDF (a path or a file:// address), or "" for none.
        #[qproperty(QString, source)]
        /// How many pages it has; 0 until it's open, and for one that can't
        /// be read (damaged, a password).
        #[qproperty(i32, page_count)]
        /// Its process is starting.
        #[qproperty(bool, opening)]
        /// Nothing of it can be shown: a limit was hit, its process ended,
        /// or Qt's PDF plugin isn't installed.
        #[qproperty(bool, failed)]
        /// What a page's picture address starts with; its index follows.
        #[qproperty(QString, pages)]
        type PdfPages = super::PdfPagesRust;
    }

    impl cxx_qt::Threading for PdfPages {}
    impl cxx_qt::Initialize for PdfPages {}
}

use core::pin::Pin;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, Write};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::pdf_protocol::{
    ANSWER_WORDS, MAGIC, MAX_PAGES, MAX_SIDE, NO_PLUGIN, OK, UNREADABLE, pack, plausible, unpack,
};

/// How long opening a document, or drawing one page, may take.
const TIME: Duration = Duration::from_secs(30);
/// How many processes a document may use up. After that its other pages
/// count as ones that can't be drawn.
const MAX_ENDED: usize = 8;

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A drawn page: premultiplied ARGB32, `width * height * 4` bytes.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// What a process said about its document, when it could.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opened {
    /// This many pages (0: it can't be read).
    Pages(u32),
    NoPlugin,
}

/// The process ended, was too slow or made no sense: it's of no more use.
#[derive(Debug)]
struct Broken(&'static str);

/// Fill `buf` before `end`, however slowly the bytes come.
fn read_by(from: &mut UnixStream, buf: &mut [u8], end: Instant) -> Result<(), Broken> {
    let mut at = 0;
    while at < buf.len() {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() || from.set_read_timeout(Some(left)).is_err() {
            return Err(Broken("too slow"));
        }
        match from.read(&mut buf[at..]) {
            Ok(0) => return Err(Broken("ended")),
            Ok(n) => at += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Err(Broken("too slow")),
            Err(_) => return Err(Broken("ended")),
        }
    }
    Ok(())
}

fn read_answer(from: &mut UnixStream, end: Instant) -> Result<[u32; ANSWER_WORDS], Broken> {
    let mut head = [0u8; ANSWER_WORDS * 4];
    read_by(from, &mut head, end)?;
    unpack(&head).ok_or(Broken("made no sense"))
}

/// The first answer: how many pages.
fn read_opened(from: &mut UnixStream, time: Duration) -> Result<Opened, Broken> {
    match read_answer(from, Instant::now() + time)? {
        [_, OK, count @ 1..=MAX_PAGES, 0, 0] => Ok(Opened::Pages(count)),
        [_, UNREADABLE, 0, 0, 0] => Ok(Opened::Pages(0)),
        [_, NO_PLUGIN, 0, 0, 0] => Ok(Opened::NoPlugin),
        _ => Err(Broken("made no sense")),
    }
}

/// Ask for a page, `width` pixels wide. None: it can't be drawn.
fn ask(
    process: &mut UnixStream,
    page: u32,
    width: u32,
    time: Duration,
) -> Result<Option<Picture>, Broken> {
    let end = Instant::now() + time;
    let width = width.clamp(1, MAX_SIDE);
    // (Twelve bytes, into a socket it has read empty: never waits.)
    process
        .write_all(&pack([MAGIC, page, width]))
        .map_err(|_| Broken("ended"))?;
    let (w, h, bytes) = match read_answer(process, end)? {
        [_, OK, w, h, bytes] if plausible(width, w, h, bytes) => (w, h, bytes),
        [_, UNREADABLE, 0, 0, 0] => return Ok(None),
        _ => return Err(Broken("made no sense")),
    };
    let mut pixels = vec![0u8; bytes as usize];
    read_by(process, &mut pixels, end)?;
    Ok(Some(Picture {
        width: w,
        height: h,
        pixels,
    }))
}

/// Who waits for a page. Dropped without a picture, it's told that there
/// is none.
pub trait Waiting: Send {
    /// Whether the page is still to be drawn (not scrolled past).
    fn wanted(&self) -> bool;
    fn picture(&self, picture: &Picture);
}

struct Ask {
    page: u32,
    width: u32,
    waiting: Box<dyn Waiting>,
}

/// A document's process, as its worker and whoever closes it share it.
#[derive(Default)]
struct Shared {
    closed: AtomicBool,
    child: Mutex<Option<Child>>,
}

impl Shared {
    /// End the process at once; the worker, waiting for it, then stops.
    fn close(&self) {
        let mut child = lock(&self.child);
        self.closed.store(true, Ordering::SeqCst);
        if let Some(c) = child.as_mut() {
            let _ = c.kill();
        }
    }
}

/// The production process: none of OST's environment but where the loader
/// and Qt find their files (AppImage, Flatpak), `/` as its folder.
fn command() -> Command {
    // (The running file itself: once an update has put another in its place,
    // current_exe names one that's gone.)
    let mut c = Command::new("/proc/self/exe");
    c.arg0("ost-desktop")
        .arg(crate::pdf_child::CHILD_FLAG)
        .env_clear()
        // Qt's own event loop in its threads: GLib's ends the process when
        // it can't have what the filter refuses.
        .env("QT_NO_GLIB", "1")
        .current_dir("/");
    for k in ["LD_LIBRARY_PATH", "QT_PLUGIN_PATH"] {
        if let Some(v) = std::env::var_os(k) {
            c.env(k, v);
        }
    }
    c
}

/// The worker's side of a document.
struct Worker<'a> {
    file: File,
    shared: &'a Shared,
    command: &'a dyn Fn() -> Command,
    time: Duration,
    process: Option<UnixStream>,
    ended: usize,
}

impl Worker<'_> {
    /// Start a process and hear how many pages there are. (On the thread
    /// that waits for it: the process ends with the thread that started it,
    /// PR_SET_PDEATHSIG.)
    fn start(&mut self) -> Result<Opened, Broken> {
        let (mut ours, theirs) = UnixStream::pair().map_err(|_| Broken("couldn't start"))?;
        {
            let mut child = lock(&self.shared.child);
            if self.shared.closed.load(Ordering::SeqCst) {
                return Err(Broken("closed"));
            }
            let start = || -> std::io::Result<Child> {
                // (Both share the file's position; the last one moved it.)
                self.file.rewind()?;
                (self.command)()
                    .stdin(self.file.try_clone()?)
                    .stdout(OwnedFd::from(theirs))
                    .stderr(Stdio::null())
                    .spawn()
            };
            *child = Some(start().map_err(|_| Broken("couldn't start"))?);
        }
        let opened = read_opened(&mut ours, self.time)?;
        self.process = Some(ours);
        Ok(opened)
    }

    fn end(&mut self) {
        self.process = None;
        // (Not locked while it waits: closing never does.)
        let child = lock(&self.shared.child).take();
        if let Some(mut child) = child {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// The process is of no more use: end it and say so in the log.
    fn gave_up(&mut self, what: &Broken) {
        self.end();
        self.ended += 1;
        if !self.shared.closed.load(Ordering::SeqCst) {
            tracing::warn!("PDF preview: the process that draws pages {}", what.0);
        }
    }

    fn page(&mut self, page: u32, width: u32, count: u32) -> Option<Picture> {
        if self.process.is_none() {
            if self.ended >= MAX_ENDED {
                return None;
            }
            match self.start() {
                Ok(Opened::Pages(n)) if n == count => {}
                Ok(_) => {
                    self.gave_up(&Broken("read the document differently"));
                    return None;
                }
                Err(e) => {
                    self.gave_up(&e);
                    return None;
                }
            }
        }
        match ask(self.process.as_mut()?, page, width, self.time) {
            Ok(picture) => picture,
            Err(e) => {
                self.gave_up(&e);
                None
            }
        }
    }
}

/// A document's worker, until `asks` closes: `opened` hears how many pages
/// it has, or None when nothing of it can be shown, which may also turn out
/// later, once none of its pages could be drawn.
fn work(
    path: &std::path::Path,
    shared: &Shared,
    command: &dyn Fn() -> Command,
    time: Duration,
    asks: &mpsc::Receiver<Ask>,
    opened: &dyn Fn(Option<u32>),
) {
    let file = match File::open(path) {
        Ok(f) if f.metadata().is_ok_and(|m| m.is_file()) => f,
        _ => return opened(Some(0)),
    };
    let mut worker = Worker {
        file,
        shared,
        command,
        time,
        process: None,
        ended: 0,
    };
    let count = match worker.start() {
        Ok(Opened::Pages(count)) => count,
        Ok(Opened::NoPlugin) => {
            tracing::warn!("PDF preview: Qt's PDF image plugin (libqpdf.so) isn't installed");
            worker.end();
            return opened(None);
        }
        Err(e) => {
            worker.gave_up(&e);
            return opened(None);
        }
    };
    opened(Some(count));
    let mut bad = HashSet::new();
    let mut waiting = Vec::new();
    // The newest first, as Qt's image loader takes its own: after a quick
    // scroll the page in view doesn't wait for those passed.
    while let Some(ask) = {
        waiting.extend(asks.try_iter());
        waiting.pop().or_else(|| asks.recv().ok())
    } {
        if shared.closed.load(Ordering::SeqCst) {
            break;
        }
        // (Scrolled past while others were drawn.)
        if !ask.waiting.wanted() {
            continue;
        }
        let page = ask.page;
        let picture = (page < count && !bad.contains(&page))
            .then(|| worker.page(page, ask.width, count))
            .flatten();
        let closed = shared.closed.load(Ordering::SeqCst);
        if picture.is_none() && page < count && !closed && bad.insert(page) {
            tracing::info!("PDF preview: page {} can't be drawn", page + 1);
            if bad.len() == count as usize {
                opened(None);
            }
        }
        if let Some(picture) = &picture {
            ask.waiting.picture(picture);
        }
    }
    worker.end();
}

/// The open documents, for the image provider.
static DOCUMENTS: Mutex<Option<HashMap<u64, mpsc::Sender<Ask>>>> = Mutex::new(None);

/// An open document; its process ends when this is dropped.
struct Document {
    id: u64,
    shared: Arc<Shared>,
}

impl Document {
    fn open(
        path: std::path::PathBuf,
        opened: impl Fn(u64, Option<u32>) + Send + 'static,
    ) -> std::io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let shared = Arc::new(Shared::default());
        let (send, asks) = mpsc::channel();
        let theirs = shared.clone();
        std::thread::Builder::new()
            .name("ost-pdf-pages".into())
            .spawn(move || {
                let opened = |count| opened(id, count);
                work(&path, &theirs, &command, TIME, &asks, &opened);
            })?;
        lock(&DOCUMENTS).get_or_insert_default().insert(id, send);
        Ok(Self { id, shared })
    }
}

impl Drop for Document {
    fn drop(&mut self) {
        if let Some(all) = lock(&DOCUMENTS).as_mut() {
            all.remove(&self.id);
        }
        self.shared.close();
    }
}

#[derive(Default)]
pub struct PdfPagesRust {
    source: QString,
    page_count: i32,
    opening: bool,
    failed: bool,
    pages: QString,
    document: Option<Document>,
}

impl cxx_qt::Initialize for qobject::PdfPages {
    fn initialize(self: Pin<&mut Self>) {
        self.on_source_changed(|this| this.open()).release();
    }
}

impl qobject::PdfPages {
    /// `source` is another one.
    fn open(mut self: Pin<&mut Self>) {
        // (The last one's process goes first.)
        self.as_mut().rust_mut().document = None;
        self.as_mut().set_page_count(0);
        self.as_mut().set_failed(false);
        let path = self.source.to_string();
        if path.is_empty() {
            self.as_mut().set_opening(false);
            return;
        }
        let qt = self.qt_thread();
        let opened = move |id, count| {
            let _ = qt.queue(move |this| this.opened(id, count));
        };
        match Document::open(crate::link_gate::file_url_to_path(&path), opened) {
            Ok(document) => {
                let pages = format!("image://pdfpage/{}/", document.id);
                self.as_mut().set_pages(QString::from(pages.as_str()));
                self.as_mut().rust_mut().document = Some(document);
                self.as_mut().set_opening(true);
            }
            Err(e) => {
                tracing::warn!("PDF preview: no thread: {e}");
                self.as_mut().set_opening(false);
                self.as_mut().set_failed(true);
            }
        }
    }

    /// The worker of document `id` has it open, or nothing of it can be
    /// shown.
    fn opened(mut self: Pin<&mut Self>, id: u64, count: Option<u32>) {
        if self.document.as_ref().is_none_or(|d| d.id != id) {
            return;
        }
        self.as_mut().set_opening(false);
        match count {
            Some(n) => self.as_mut().set_page_count(i32::try_from(n).unwrap_or(0)),
            None => self.as_mut().set_failed(true),
        }
    }
}

unsafe extern "C" {
    // src/pdfpages.cpp: what the image loader waits on, until ost_pdf_finish
    // frees it.
    fn ost_pdf_wanted(waiting: *const core::ffi::c_void) -> bool;
    fn ost_pdf_picture(waiting: *const core::ffi::c_void, w: i32, h: i32, pixels: *const u8);
    fn ost_pdf_finish(waiting: *mut core::ffi::c_void);
}

/// The image loader, waiting for a page.
struct Loader(*mut core::ffi::c_void);
// SAFETY: pdfpages.cpp locks what it points to, so any one thread may use it.
unsafe impl Send for Loader {}

impl Waiting for Loader {
    fn wanted(&self) -> bool {
        // SAFETY: freed only by this value's drop.
        unsafe { ost_pdf_wanted(self.0) }
    }
    fn picture(&self, p: &Picture) {
        assert_eq!(p.pixels.len(), p.width as usize * p.height as usize * 4);
        // SAFETY: as above; the pixels are w * h * 4 live bytes (just
        // checked), copied during the call, and both sides are at most
        // MAX_SIDE (`plausible`).
        unsafe { ost_pdf_picture(self.0, p.width as i32, p.height as i32, p.pixels.as_ptr()) }
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        // SAFETY: the only call that frees it, and the last use.
        unsafe { ost_pdf_finish(self.0) }
    }
}

/// The image loader asks for page `page` of the open document `document`
/// (src/pdfpages.cpp, on Qt's image loading thread). Never waits.
#[unsafe(no_mangle)]
pub extern "C" fn ost_pdf_request(
    document: u64,
    page: u32,
    width: i32,
    waiting: *mut core::ffi::c_void,
) {
    let waiting = Box::new(Loader(waiting));
    crate::ffi::guard("ost_pdf_request", (), move || {
        let width = u32::try_from(width).unwrap_or(0);
        if let Some(asks) = lock(&DOCUMENTS).as_ref().and_then(|d| d.get(&document)) {
            // (A worker that's gone drops it: no picture.)
            let _ = asks.send(Ask {
                page,
                width,
                waiting,
            });
        }
    });
}

#[cfg(test)]
#[path = "pdf_pages_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "pdf_pages_process_tests.rs"]
mod process_tests;
