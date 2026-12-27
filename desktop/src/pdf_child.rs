// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The process a PDF preview's pages are drawn in (TASK-1284):
//! `ost-desktop --pdf-pages`, one for each document shown, as
//! ka_sandbox.rs starts one for Copilot's plans. A PDF somebody sent reaches
//! large C++ libraries (PDFium, OpenJPEG); what they do with a crafted one,
//! they do here, not in OST.
//!
//! The document is its stdin, a descriptor OST opened for reading; its
//! stdout is the socket it's asked through (pdf_protocol.rs). It goes when
//! that socket closes, and the kernel ends it when OST ends. Before it reads
//! a byte of the document it limits itself (memory, CPU time, descriptors;
//! no core files, no file writes), loads Qt's PDF image plugin, and then
//! gives up the rest: Landlock leaves it the shared fonts to read (PDFium
//! draws text whose font isn't in the document with them) and no other file,
//! and a seccomp filter refuses sockets, programs, processes, writes to
//! files and executable memory. Without Landlock it can open no file at all,
//! and such text falls back to PDFium's own fonts.

use std::fs::File;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;

use crate::pdf_protocol::{
    ANSWER_WORDS, ASK_WORDS, MAGIC, MAX_PAGES, NO_PLUGIN, OK, UNREADABLE, fit, pack, unpack,
};

/// The argument that starts it.
pub const CHILD_FLAG: &str = "--pdf-pages";
/// The most memory it may hold: a page's own pictures at full size, the
/// largest page drawn (64 MB, twice) and PDFium.
const MEMORY: u64 = 1 << 30;
/// CPU seconds for opening the document, and again for each page. OST's own
/// limit is a wall clock; this one holds when OST can't look.
const CPU_SECONDS: u64 = 25;
/// Where PDFium looks for fonts is under these; some there are links to
/// other folders under them.
const FONTS: [&std::ffi::CStr; 2] = [c"/usr/share", c"/usr/local/share"];

unsafe extern "C" {
    // src/pdfpages.cpp
    fn ost_pdf_open(fd: i32, data: *const u8, len: usize) -> *mut core::ffi::c_void;
    fn ost_pdf_count(doc: *mut core::ffi::c_void) -> i32;
    fn ost_pdf_size(doc: *mut core::ffi::c_void, page: i32, w: *mut i32, h: *mut i32) -> bool;
    fn ost_pdf_draw(doc: *mut core::ffi::c_void, w: i32, h: i32, out: *mut u8) -> bool;
}

/// What pages are drawn from.
pub trait Document {
    fn count(&mut self) -> u32;
    /// A page's own width and height.
    fn size(&mut self, page: u32) -> Option<(i32, i32)>;
    /// The page `size` was last asked about, into `out` (w * h * 4 bytes).
    fn draw(&mut self, w: u32, h: u32, out: &mut [u8]) -> bool;
}

/// A document open in pdfpages.cpp, which never frees it.
struct Pdf(*mut core::ffi::c_void);

impl Pdf {
    fn new(fd: i32, data: Option<&[u8]>) -> Option<Self> {
        let (at, len) = data.map_or((std::ptr::null(), 0), |d| (d.as_ptr(), d.len()));
        // SAFETY: `at` is null or `len` live bytes, which are copied.
        let doc = unsafe { ost_pdf_open(fd, at, len) };
        (!doc.is_null()).then_some(Self(doc))
    }
}

impl Document for Pdf {
    fn count(&mut self) -> u32 {
        // SAFETY: a live document from ost_pdf_open, used by one thread.
        u32::try_from(unsafe { ost_pdf_count(self.0) }).unwrap_or(0)
    }
    fn size(&mut self, page: u32) -> Option<(i32, i32)> {
        let (page, mut w, mut h) = (i32::try_from(page).ok()?, 0, 0);
        // SAFETY: as in count; it writes the two live locals.
        unsafe { ost_pdf_size(self.0, page, &mut w, &mut h) }.then_some((w, h))
    }
    fn draw(&mut self, w: u32, h: u32, out: &mut [u8]) -> bool {
        assert_eq!(out.len() as u64, u64::from(w) * u64::from(h) * 4);
        // SAFETY: as in count; `out` holds the w * h * 4 bytes it writes
        // (both sides are at most MAX_SIDE, from `fit`).
        unsafe { ost_pdf_draw(self.0, w as i32, h as i32, out.as_mut_ptr()) }
    }
}

/// The process: limits, the document, the pages asked for, exit.
pub fn child_main() -> ! {
    let code = i32::from(child_run().is_err()) * 3;
    // SAFETY: _exit only ends the process; nothing after it runs.
    unsafe { libc::_exit(code) }
}

/// The process with a document of the tests' own in place of a PDF.
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
pub fn child_main_with(doc: &mut impl Document) -> ! {
    confine();
    // SAFETY: as in child_run and child_main.
    unsafe {
        let mut ost = File::from_raw_fd(1);
        let served = lock_down().and_then(|()| serve(&mut ost, doc));
        libc::_exit(i32::from(served.is_err()) * 3)
    }
}

fn child_run() -> std::io::Result<()> {
    confine();
    // SAFETY: stdout is this process's own, and nothing else in it (no
    // print, no logging) uses descriptor 1.
    let mut ost = unsafe { File::from_raw_fd(1) };
    // The plugin, its libraries and PDFium's start need files: a document of
    // OST's own loads them before the filter goes on. (Never freed, so they stay.)
    if !Pdf::new(-1, Some(OWN_PDF)).is_some_and(|mut own| draw_own(&mut own)) {
        return ost.write_all(&pack([MAGIC, NO_PLUGIN, 0, 0, 0]));
    }
    lock_down()?;
    match Pdf::new(0, None) {
        Some(mut doc) => serve(&mut ost, &mut doc),
        None => ost.write_all(&pack([MAGIC, UNREADABLE, 0, 0, 0])),
    }
}

/// One small page with a line of text. (PDFium finds its objects without a
/// cross-reference table.)
const OWN_PDF: &[u8] = b"%PDF-1.4\n\
1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n\
2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n\
3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 20 20]/Contents 4 0 R\
/Resources<</Font<</F 5 0 R>>>>>>endobj\n\
4 0 obj<</Length 24>>stream\n\
BT /F 9 Tf 2 2 Td(a)Tj ET\nendstream endobj\n\
5 0 obj<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>endobj\n\
trailer<</Root 1 0 R>>\n%%EOF\n";

fn draw_own(own: &mut Pdf) -> bool {
    own.count() == 1 && own.size(0).is_some() && own.draw(20, 20, &mut [0; 1600])
}

/// Tell OST how many pages there are, then draw what it asks for until it
/// hangs up.
pub fn serve(ost: &mut (impl Read + Write), doc: &mut impl Document) -> std::io::Result<()> {
    let count = doc.count().min(MAX_PAGES);
    let status = if count == 0 { UNREADABLE } else { OK };
    ost.write_all(&pack([MAGIC, status, count, 0, 0]))?;
    if count == 0 {
        return Ok(());
    }
    loop {
        let mut ask = [0u8; ASK_WORDS * 4];
        ost.read_exact(&mut ask)?;
        let Some([_, page, width]) = unpack(&ask) else {
            return Err(std::io::ErrorKind::InvalidData.into());
        };
        more_cpu(CPU_SECONDS);
        let drawn = (page < count).then(|| draw(doc, page, width)).flatten();
        let head: [u32; ANSWER_WORDS] = match &drawn {
            Some((w, h, pixels)) => [MAGIC, OK, *w, *h, pixels.len() as u32],
            None => [MAGIC, UNREADABLE, 0, 0, 0],
        };
        ost.write_all(&pack(head))?;
        if let Some((_, _, pixels)) = drawn {
            ost.write_all(&pixels)?;
        }
    }
}

/// A page `width` pixels wide, or smaller where a page of its size would
/// pass the limits.
fn draw(doc: &mut impl Document, page: u32, width: u32) -> Option<(u32, u32, Vec<u8>)> {
    let (w, h) = fit(doc.size(page)?, width)?;
    let mut pixels = vec![0u8; w as usize * h as usize * 4];
    doc.draw(w, h, &mut pixels).then_some((w, h, pixels))
}

fn limit(what: libc::__rlimit_resource_t, soft: u64, hard: u64) {
    let r = libc::rlimit {
        rlim_cur: soft,
        rlim_max: hard,
    };
    // SAFETY: setrlimit reads the live struct only.
    unsafe { libc::setrlimit(what, &r) };
}

/// `seconds` of CPU time from now on; past them the kernel ends the process.
fn more_cpu(seconds: u64) {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime fills the live struct.
    unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut t) };
    let used = u64::try_from(t.tv_sec).unwrap_or(0);
    limit(libc::RLIMIT_CPU, used + 1 + seconds, libc::RLIM_INFINITY);
}

/// The process's own limits, first thing, and its end with OST's.
fn confine() {
    // SAFETY: prctl with integers and one live C string. OST starts this
    // process from the thread that waits for it, whose end is the signal's
    // cause.
    unsafe {
        libc::prctl(
            libc::PR_SET_PDEATHSIG,
            libc::SIGKILL as libc::c_ulong,
            0,
            0,
            0,
        );
        libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1 as libc::c_ulong, 0, 0, 0);
        // (Process lists would say "exe": see pdf_pages.rs's command.)
        libc::prctl(libc::PR_SET_NAME, c"ost-pdf-pages".as_ptr());
    }
    limit(libc::RLIMIT_CORE, 0, 0);
    limit(libc::RLIMIT_FSIZE, 0, 0);
    limit(libc::RLIMIT_DATA, MEMORY, MEMORY);
    limit(libc::RLIMIT_NOFILE, 32, 32);
    more_cpu(CPU_SECONDS);
    // SAFETY: close_range takes integers and touches no memory; no Rust
    // value owns a descriptor yet (this runs first thing in main).
    unsafe { libc::syscall(libc::SYS_close_range, 3u32, u32::MAX, 0u32) };
}

/// Files and system calls: what drawing needs, and nothing else.
fn lock_down() -> std::io::Result<()> {
    let fonts = only_fonts();
    for filter in [no_clone3(), filter(fonts)] {
        let filter = filter.map_err(std::io::Error::other)?;
        seccompiler::apply_filter_all_threads(&filter).map_err(std::io::Error::other)?;
    }
    Ok(())
}

/// Landlock: from now on this process opens files under [`FONTS`] for
/// reading and no others. False where the kernel has no Landlock.
fn only_fonts() -> bool {
    // linux/landlock.h: read a file, list a folder; the rights to know of
    // for each version of its interface (writes, new files, devices, …).
    const READ: u64 = 1 << 2 | 1 << 3;
    #[repr(C, packed)]
    struct Beneath {
        allowed: u64,
        folder: i32,
    }
    // SAFETY: a null pointer with size 0 and flag 1 asks for the version.
    let version = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<u64>(),
            0usize,
            1u32,
        )
    };
    let all: u64 = match version {
        ..=0 => return false,
        1 => (1 << 13) - 1,
        2 => (1 << 14) - 1,
        _ => (1 << 15) - 1,
    };
    // SAFETY: the attribute is one live u64, of the size given.
    let rules =
        unsafe { libc::syscall(libc::SYS_landlock_create_ruleset, &all, 8usize, 0u32) } as i32;
    if rules < 0 {
        return false;
    }
    for folder in FONTS {
        // SAFETY: a NUL-terminated path; the descriptor is closed below.
        let fd = unsafe { libc::open(folder.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) };
        if fd < 0 {
            continue;
        }
        let beneath = Beneath {
            allowed: READ,
            folder: fd,
        };
        // SAFETY: rule type 1 (path beneath) reads the live struct; both
        // descriptors are this function's own.
        unsafe {
            libc::syscall(libc::SYS_landlock_add_rule, rules, 1u32, &beneath, 0u32);
            libc::close(fd);
        }
    }
    // SAFETY: integers only; the descriptor is this function's own.
    unsafe {
        let on = libc::syscall(libc::SYS_landlock_restrict_self, rules, 0u32) == 0;
        libc::close(rules);
        on
    }
}

#[cfg(target_arch = "x86_64")]
const ARCH: seccompiler::TargetArch = seccompiler::TargetArch::x86_64;
#[cfg(target_arch = "aarch64")]
const ARCH: seccompiler::TargetArch = seccompiler::TargetArch::aarch64;

/// clone3 as on a kernel without it (ENOSYS): a filter can't see its flags,
/// which lie in memory, and glibc then starts a thread with clone, whose
/// flags it can.
fn no_clone3() -> Result<seccompiler::BpfProgram, seccompiler::BackendError> {
    use seccompiler::SeccompAction::{Allow, Errno};
    let rules = [(libc::SYS_clone3, vec![])].into_iter().collect();
    seccompiler::SeccompFilter::new(rules, Allow, Errno(libc::ENOSYS as u32), ARCH)?.try_into()
}

/// The seccomp program: an allow list. Any other call fails (EPERM) rather
/// than ends the process, so a library's harmless extra call on another
/// distribution doesn't cost the preview.
fn filter(fonts: bool) -> Result<seccompiler::BpfProgram, seccompiler::BackendError> {
    use seccompiler::{
        SeccompAction, SeccompCmpArgLen as Len, SeccompCmpOp as Op, SeccompCondition as Cond,
        SeccompFilter, SeccompRule,
    };
    let is = |arg: u8, v: u64| Cond::new(arg, Len::Dword, Op::Eq, v);
    let without = |arg: u8, bits: i32| Cond::new(arg, Len::Dword, Op::MaskedEq(bits as u64), 0);
    let mut rules: std::collections::BTreeMap<i64, Vec<SeccompRule>> = [
        libc::SYS_read,
        libc::SYS_pread64,
        // (No file is open for writing, and none can be opened.)
        libc::SYS_write,
        libc::SYS_lseek,
        libc::SYS_close,
        libc::SYS_fstat,
        libc::SYS_newfstatat,
        libc::SYS_statx,
        libc::SYS_getdents64,
        libc::SYS_brk,
        libc::SYS_munmap,
        libc::SYS_mremap,
        libc::SYS_madvise,
        libc::SYS_futex,
        libc::SYS_clock_gettime,
        libc::SYS_gettimeofday,
        libc::SYS_getrandom,
        libc::SYS_getpid,
        libc::SYS_gettid,
        libc::SYS_sched_yield,
        libc::SYS_rt_sigprocmask,
        libc::SYS_rt_sigreturn,
        libc::SYS_rt_sigaction,
        libc::SYS_set_robust_list,
        libc::SYS_rseq,
        // Each of those has Qt's event loop, which wakes through one.
        libc::SYS_eventfd2,
        libc::SYS_ppoll,
        // (no_clone3 answers it.)
        libc::SYS_clone3,
        libc::SYS_sigaltstack,
        libc::SYS_restart_syscall,
        libc::SYS_exit,
        libc::SYS_exit_group,
    ]
    .into_iter()
    .map(|call| (call, vec![]))
    .collect();
    let no_code = vec![SeccompRule::new(vec![without(2, libc::PROT_EXEC)?])?];
    rules.insert(libc::SYS_mmap, no_code.clone());
    rules.insert(libc::SYS_mprotect, no_code);
    // Threads (Qt draws large pictures with several), never processes.
    let thread = (libc::CLONE_THREAD | libc::CLONE_VM) as u64;
    let thread = Cond::new(0, Len::Dword, Op::MaskedEq(thread), thread)?;
    rules.insert(libc::SYS_clone, vec![SeccompRule::new(vec![thread])?]);
    // (more_cpu.)
    let cpu = vec![is(0, 0)?, is(1, u64::from(libc::RLIMIT_CPU))?];
    rules.insert(libc::SYS_prlimit64, vec![SeccompRule::new(cpu)?]);
    if fonts {
        let writes = libc::O_ACCMODE | libc::O_CREAT | libc::O_TRUNC;
        let read = vec![SeccompRule::new(vec![without(2, writes)?])?];
        rules.insert(libc::SYS_openat, read);
    }
    SeccompFilter::new(
        rules,
        SeccompAction::Errno(libc::EPERM as u32),
        SeccompAction::Allow,
        ARCH,
    )?
    .try_into()
}
