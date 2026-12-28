// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! Web views that would stay blank get a picture (TASK-0970).
//!
//! Qt WebEngine draws a page into a dma_buf and hands that to Qt Quick. It
//! takes for granted that the driver can do so (all but NVIDIA's); where it
//! can't, Qt WebEngine has no other way with OpenGL: every page loads and
//! runs, and its view stays empty (or, from Qt 6.11.1 on, OST can end).
//! Mesa's D3D12 driver under WSLg is such a driver, and not the only one: an
//! X server without DRI3 leads there too, and Mesa's zink on a Vulkan driver
//! that doesn't share its memory. `--disable-gpu-compositing` lets Chromium
//! put the page together itself; Qt Quick stays on the GPU.
//!
//! Qt WebEngine reads its flags once, as the first web view is made, and
//! the environment may only change while `main` is the only thread. So OST
//! asks ahead: [`Situation::read`] says whether and how to ask, a child
//! process ([`ask_in_a_child`]) asks the driver itself
//! (src/web_gpu_probe.cpp), and [`decide`] chooses. A driver that crashes or
//! hangs takes only the child with it. Whatever isn't sure changes nothing.
//!
//! Asking an OpenGL driver costs a start tens of milliseconds, so EGL is
//! only asked where a cheap sign makes a driver without dma_buf likely:
//! WSL's GPU device, or no DRM render node this user can open. With GLX the
//! X server is asked first, which costs next to nothing; under WSL its word
//! isn't enough, and the driver is asked too.

use std::ffi::OsString;
use std::time::Duration;

/// What OST adds to Qt WebEngine's flags.
pub const FALLBACK: &str = "--disable-gpu-compositing";

/// The longest the driver may take to answer: a cold D3D12 driver needs
/// hundreds of milliseconds, a good one a few tens.
const LIMIT: Duration = Duration::from_secs(3);

/// How Qt draws on this display: what its driver is asked through.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    EglWayland = 0,
    GlxX11 = 1,
    EglX11 = 2,
    /// GLX, with the driver's name whatever the X server says ([`decide`]).
    GlxX11Named = 3,
}

/// What a start knows before it asks any driver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Situation {
    /// Why not to ask at all; None: ask.
    pub skip: Option<&'static str>,
    /// How Qt would draw, in the order it tries its platforms.
    pub ways: Vec<Way>,
    /// WSL's GPU device is there (/dev/dxg).
    pub dxg: bool,
    /// A DRM render node this user can open.
    pub render_node: bool,
}

impl Situation {
    /// This start's: `env` its variables, `flags` the
    /// QTWEBENGINE_CHROMIUM_FLAGS the person set (before OST changed it),
    /// `args` its arguments.
    pub fn read(
        env: impl Fn(&str) -> Option<OsString>,
        flags: Option<OsString>,
        args: &[String],
        dxg: bool,
        render_node: bool,
    ) -> Situation {
        let text = |k: &str| {
            env(k)
                .map(|v| v.to_string_lossy().into_owned())
                .filter(|v| !v.is_empty())
        };
        // (As Qt Quick picks its backend: "rhi" is the GPU one.)
        let quick = text("QT_QUICK_BACKEND").or_else(|| text("QMLSCENE_DEVICE"));
        let ways = ways(&text, args);
        let skip = if flags.is_some() {
            // (Empty too: the way to say "no flags".)
            Some("QTWEBENGINE_CHROMIUM_FLAGS is set, and stays as it is")
        } else if env("QTWEBENGINE_FORCE_USE_GBM").is_some() {
            Some("QTWEBENGINE_FORCE_USE_GBM is set, and stays as it is")
        } else if quick.is_some_and(|q| q != "rhi") {
            Some("Qt Quick draws without the GPU, and web views with it")
        } else if text("QSG_RHI_BACKEND").is_some_and(|b| b == "vulkan") {
            Some("Qt Quick draws with Vulkan, and web views with it")
        } else if ways.is_empty() {
            Some("no Wayland or X11 display to ask")
        } else {
            None
        };
        Situation {
            skip,
            ways,
            dxg,
            render_node,
        }
    }
}

/// The ways Qt tries, from its variables and options: Wayland before X11
/// where both are there, GLX before EGL on X11.
fn ways(text: &impl Fn(&str) -> Option<String>, args: &[String]) -> Vec<Way> {
    let after = |o: &str| {
        args.iter()
            .position(|a| a == o)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    // (A display named in the arguments isn't the one the probe would open.)
    if after("-display").is_some() {
        return Vec::new();
    }
    let platforms = after("-platform")
        .or_else(|| text("QT_QPA_PLATFORM"))
        .unwrap_or_else(|| {
            let mut p = Vec::new();
            if text("WAYLAND_DISPLAY").is_some()
                || text("XDG_SESSION_TYPE").is_some_and(|t| t == "wayland")
            {
                p.push("wayland");
            }
            if text("DISPLAY").is_some() {
                p.push("xcb");
            }
            p.join(";")
        });
    let x11 = match text("QT_XCB_GL_INTEGRATION").as_deref() {
        Some("none") => None,
        Some("xcb_egl") => Some(Way::EglX11),
        _ => Some(Way::GlxX11),
    };
    platforms
        .split(';')
        .filter_map(|p| match p.split(':').next().unwrap_or_default() {
            // (A socket handed down as WAYLAND_SOCKET serves one client:
            // OST's window, not the probe.)
            "wayland" | "wayland-egl" if text("WAYLAND_SOCKET").is_none() => Some(Way::EglWayland),
            "xcb" => x11,
            _ => None,
        })
        .collect()
}

/// What the driver answered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// Its names; empty when it didn't say.
    pub renderer: String,
    pub vendor: String,
    /// It takes dma_bufs in.
    pub imports: bool,
    /// It gave a picture out as one.
    pub exports: bool,
    /// Mesa's GBM can make one instead.
    pub gbm: bool,
    /// The running Qt's version.
    pub qt: (u32, u32, u32),
}

impl Found {
    /// The probe's `key=value` lines; what went wrong instead where it says
    /// so, or where the answer isn't whole.
    pub fn parse(answer: &str) -> Result<Found, String> {
        let of = |key: &str| {
            answer
                .lines()
                .rev()
                .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
        };
        if let Some(e) = of("error") {
            return Err(clean(e));
        }
        let yes = |key: &str| match of(key) {
            Some("1") => Ok(true),
            Some("0") => Ok(false),
            _ => Err("the graphics driver's answer isn't whole".to_string()),
        };
        let mut qt = of("qt")
            .unwrap_or_default()
            .split('.')
            .map(|n| n.parse().unwrap_or(0));
        let mut number = || qt.next().unwrap_or(0);
        Ok(Found {
            renderer: clean(of("renderer").unwrap_or_default()),
            vendor: clean(of("vendor").unwrap_or_default()),
            imports: yes("imports")?,
            exports: yes("exports")?,
            gbm: yes("gbm")?,
            qt: (number(), number(), number()),
        })
    }

    /// Whether Qt WebEngine gets a dma_buf from this driver: up to Qt
    /// 6.11.0 only as an EGL export, later from GBM first.
    fn shares(&self) -> bool {
        self.imports && (self.exports || (self.gbm && self.qt >= (6, 11, 1)))
    }
}

/// A driver's text for a log line: printable, and not without end.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(120)
        .collect::<String>()
        .trim()
        .to_string()
}

/// What a start does about its web views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    /// Add [`FALLBACK`] to Qt WebEngine's flags.
    pub fall_back: bool,
    /// What was found, what was chosen and why, for the log.
    pub line: String,
}

impl Decision {
    fn leave(why: &str) -> Decision {
        Decision {
            fall_back: false,
            line: format!("nothing changed: {why}"),
        }
    }
}

/// Chooses for `at`, asking `ask` only where [`Situation::read`] and the
/// cheap signs leave a question.
pub fn decide(at: &Situation, mut ask: impl FnMut(Way) -> Result<Found, String>) -> Decision {
    if let Some(why) = at.skip {
        return Decision::leave(why);
    }
    let mut trouble = String::new();
    for way in &at.ways {
        if *way != Way::GlxX11 && at.render_node && !at.dxg {
            return Decision::leave("not asked, the GPU has a render node");
        }
        // (Under WSL the X server may give its clients a DRM device, the
        // kernel's vgem say, that isn't the GPU's: only the driver's name
        // tells D3D12 there.)
        let way = match way {
            Way::GlxX11 if at.dxg => Way::GlxX11Named,
            other => *other,
        };
        match ask(way) {
            Ok(found) => return judge(&found),
            // (Qt goes on to its next platform too.)
            Err(e) => trouble = e,
        }
    }
    Decision::leave(&format!(
        "couldn't tell whether the graphics driver can share pictures ({trouble})"
    ))
}

/// Chooses for the driver `found`.
fn judge(found: &Found) -> Decision {
    let name = found.renderer.to_lowercase();
    let is = |n: &str| name.contains(n);
    let who = &found.renderer;
    // Under WSLg the GPU has no dma_buf, whoever made it: before NVIDIA's
    // name, which this driver carries too on such a GPU.
    if name.starts_with("d3d12") {
        return Decision {
            fall_back: true,
            line: format!("{FALLBACK} added: {who} can't share pictures with Qt Quick"),
        };
    }
    if found.shares() {
        return Decision::leave(&match who.as_str() {
            "" => "the graphics driver can share pictures with Qt Quick".to_string(),
            _ => format!("{who} can share pictures with Qt Quick"),
        });
    }
    // Chromium draws without the GPU on these by itself (id 3 in its
    // software_rendering_list.json).
    if ["software", "llvmpipe", "softpipe"].iter().any(|n| is(n)) {
        return Decision::leave(&format!("{who} draws in software, and web views with it"));
    }
    // Qt WebEngine goes another way for NVIDIA by itself.
    if is("nvidia") || found.vendor.to_lowercase().contains("nvidia") {
        return Decision::leave("Qt WebEngine has its own way for NVIDIA's driver");
    }
    if who.is_empty() {
        return Decision::leave("couldn't tell which graphics driver this is");
    }
    Decision {
        fall_back: true,
        line: format!("{FALLBACK} added: {who} can't share pictures with Qt Quick"),
    }
}

/// `flags` with [`FALLBACK`], once.
pub fn with_fallback(flags: &str) -> String {
    if flags.split_whitespace().any(|f| f == FALLBACK) {
        return flags.to_string();
    }
    format!("{flags} {FALLBACK}").trim().to_string()
}

/// Decides for this start and sets the flag. Call it in `main`, still the
/// only thread, once it is clear that this start opens a window of its own.
/// Returns the log line (the log isn't open yet) and what the answer cost.
pub fn choose(args: &[String]) -> (String, Duration) {
    let started = std::time::Instant::now();
    let decision = decide_here(args);
    if decision.fall_back {
        let flags = std::env::var("QTWEBENGINE_CHROMIUM_FLAGS").unwrap_or_default();
        crate::qt_env::set_web_flags(&with_fallback(&flags));
    }
    (decision.line, started.elapsed())
}

#[cfg(not(target_os = "linux"))]
fn decide_here(_args: &[String]) -> Decision {
    Decision::leave("not Linux")
}

#[cfg(target_os = "linux")]
fn decide_here(args: &[String]) -> Decision {
    let at = Situation::read(
        |k| std::env::var_os(k),
        crate::qt_env::persons_web_flags(),
        args,
        std::path::Path::new("/dev/dxg").exists(),
        has_render_node(std::path::Path::new("/dev/dri")),
    );
    // --web-gpu-test=<answer>: a made-up driver in place of this machine's
    // (docs/desktop.md); what the person set still wins.
    #[cfg(any(test, feature = "test-harness"))]
    if let Some(made_up) = args.iter().find_map(|a| a.strip_prefix(TEST_FLAG)) {
        let mut at = at;
        if at.ways.is_empty() {
            at.ways = vec![Way::EglWayland];
            at.skip = at.skip.filter(|s| s.starts_with("QTWEBENGINE_"));
        }
        at.dxg = true;
        return decide(&at, |_| ask_in_a_child(LIMIT, |fd| stand_in(made_up, fd)));
    }
    // Forking, and changing the environment after, is only sound alone.
    if at.skip.is_none() && !only_thread() {
        return Decision::leave("couldn't ask the graphics driver, other threads already run");
    }
    decide(&at, |way| {
        // SAFETY: in the child `ask_in_a_child` made, which has one thread
        // and ends after this; the descriptor is its open pipe.
        ask_in_a_child(LIMIT, |fd| unsafe { ost_web_gpu_probe(way as i32, fd) })
    })
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    /// Asks the driver and writes its answer to the descriptor
    /// (src/web_gpu_probe.cpp); for a process of its own.
    fn ost_web_gpu_probe(way: i32, fd: i32);
}

/// Whether `dri` (/dev/dri) has a render node this user can open; asked
/// without opening it, which would wake a sleeping GPU.
#[cfg(target_os = "linux")]
pub fn has_render_node(dri: &std::path::Path) -> bool {
    use std::os::unix::ffi::OsStrExt;
    std::fs::read_dir(dri).is_ok_and(|d| {
        d.flatten()
            .filter(|e| e.file_name().as_bytes().starts_with(b"renderD"))
            .filter_map(|e| std::ffi::CString::new(e.path().as_os_str().as_bytes()).ok())
            // SAFETY: a NUL-terminated path that outlives the call.
            .any(|p| unsafe { libc::access(p.as_ptr(), libc::R_OK | libc::W_OK) } == 0)
    })
}

#[cfg(target_os = "linux")]
fn only_thread() -> bool {
    std::fs::read_dir("/proc/self/task").is_ok_and(|d| d.count() == 1)
}

/// Runs `probe` in a child process with a pipe to write its answer to, for
/// `limit` at most. The child is gone when this returns, however it ended.
/// Only from a process with one thread.
#[cfg(target_os = "linux")]
pub fn ask_in_a_child(limit: Duration, probe: impl FnOnce(i32)) -> Result<Found, String> {
    use std::io::Read;
    use std::os::fd::{AsRawFd, IntoRawFd};
    let failed = |e: std::io::Error| format!("no process to ask it in: {e}");
    let (mut answer, theirs) = std::io::pipe().map_err(failed)?;
    // SAFETY: takes nothing and returns this process's id.
    let parent = unsafe { libc::getpid() };
    // SAFETY: this process has one thread (the caller's duty), so the child
    // is a whole copy: no lock is held by a thread it doesn't have.
    let child = unsafe { libc::fork() };
    if child < 0 {
        return Err(failed(std::io::Error::last_os_error()));
    }
    if child == 0 {
        // Nothing of OST's may run on in the child: not its caller, not its
        // exit handlers, not a panic's way up.
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            quiet_child(parent);
            probe(theirs.into_raw_fd());
        }));
        // SAFETY: ends the child at once.
        unsafe { libc::_exit(0) };
    }
    drop(theirs);
    let deadline = std::time::Instant::now() + limit;
    let mut text = Vec::new();
    let mut late = false;
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        let mut wait = libc::pollfd {
            fd: answer.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: one pollfd, which outlives the call.
        let ready = unsafe { libc::poll(&mut wait, 1, left.as_millis() as i32) };
        if ready == 0 {
            late = true;
            break;
        }
        if ready < 0 {
            if std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        let mut part = [0u8; 1024];
        match answer.read(&mut part) {
            Ok(n) if n > 0 && text.len() < 16 * 1024 => text.extend_from_slice(&part[..n]),
            // The child ended, or has far too much to say.
            _ => break,
        }
    }
    let status = end(child);
    if late && text.is_empty() {
        return Err(format!("no answer in {} s", limit.as_secs_f32()));
    }
    if let Some(status) = status
        && libc::WIFSIGNALED(status)
        && text.is_empty()
    {
        let signal = libc::WTERMSIG(status);
        return Err(format!("the driver crashed, signal {signal}"));
    }
    Found::parse(&String::from_utf8_lossy(&text))
}

/// Ends `child` and takes its status. Not waited for without end: one stuck
/// in the kernel goes when the kernel lets it.
#[cfg(target_os = "linux")]
fn end(child: libc::pid_t) -> Option<i32> {
    let mut status = 0;
    let killed = std::time::Instant::now();
    // SAFETY: the child is this process's own and not yet waited for, so
    // its id is still its own; `status` outlives each call.
    unsafe {
        // (A child that has answered is ending by itself; one that hasn't
        // is stopped. Killing one that has ended does nothing.)
        while libc::waitpid(child, &mut status, libc::WNOHANG) == 0 {
            libc::kill(child, libc::SIGKILL);
            if killed.elapsed() > Duration::from_millis(500) {
                return None;
            }
            libc::usleep(200);
        }
    }
    Some(status)
}

/// The child's own surroundings: it ends with OST, leaves no crash report,
/// and what drivers print isn't OST's.
#[cfg(target_os = "linux")]
fn quiet_child(parent: libc::pid_t) {
    // SAFETY: plain system calls on this child process; the path is a
    // NUL-terminated literal.
    unsafe {
        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
        if libc::getppid() != parent {
            libc::_exit(1);
        }
        libc::prctl(libc::PR_SET_DUMPABLE, 0);
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_RDWR | libc::O_CLOEXEC);
        if null >= 0 {
            libc::dup2(null, libc::STDOUT_FILENO);
            libc::dup2(null, libc::STDERR_FILENO);
        }
    }
}

/// The test harness's made-up driver.
#[cfg(any(test, feature = "test-harness"))]
pub const TEST_FLAG: &str = "--web-gpu-test=";

/// What the made-up driver `name` does in the child.
#[cfg(all(target_os = "linux", any(test, feature = "test-harness")))]
#[cfg_attr(ost_coverage, coverage(off))]
fn stand_in(name: &str, fd: i32) {
    use std::io::Write;
    use std::os::fd::FromRawFd;
    let (renderer, shares) = match name {
        "d3d12" => ("D3D12 (Example GPU)", 0),
        "no-export" => ("Example GPU", 0),
        "llvmpipe" => ("llvmpipe (Example)", 0),
        "shares" => ("Example GPU", 1),
        // SAFETY: ends this child as a driver's crash would.
        "crash" => unsafe {
            libc::signal(libc::SIGSEGV, libc::SIG_DFL);
            libc::raise(libc::SIGSEGV);
            return;
        },
        "hang" => loop {
            std::thread::park();
        },
        _ => return,
    };
    // SAFETY: the child's own open pipe, used by nothing else.
    let mut pipe = unsafe { std::fs::File::from_raw_fd(fd) };
    let _ = write!(
        pipe,
        "qt=6.10.2\nvendor=Example\nrenderer={renderer}\nimports={shares}\nexports={shares}\ngbm={shares}\n"
    );
}

#[cfg(test)]
#[path = "web_gpu_tests.rs"]
mod tests;
