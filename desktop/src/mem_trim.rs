//! Giving freed memory back to the system (TASK-0492).
//!
//! glibc's allocator keeps the pages of freed memory for reuse: after a
//! start, a few chat switches or a call, the process holds them though
//! nothing uses them. `trim` hands them back (`malloc_trim`), on a thread
//! of its own so the GUI thread never waits on the allocator's locks. QML
//! asks for it once the app is idle and when the window is hidden.
//!
//! `tune` sets the allocator's limits at start, before any thread exists:
//! - large blocks (decoded pictures, network buffers, message pages) are
//!   always mapped on their own, so freeing one returns it at once (glibc
//!   otherwise raises its 128 KB threshold after each such free, and those
//!   blocks then stay in the heap);
//! - at most 4 arenas, not 8 per core: every thread that allocates gets
//!   an arena, and each keeps its own freed pages.
//!
//! `OST_MALLOC_DEFAULTS=1` keeps glibc's own settings (for comparing).
//! Debug lines under the `ost_mem` target give each trim's effect.

use std::sync::atomic::{AtomicBool, Ordering};

const TARGET: &str = "ost_mem";

/// A trim is running (requests while one runs are dropped).
static RUNNING: AtomicBool = AtomicBool::new(false);

/// The allocator's limits (see the module's notes). Call first thing in
/// `main`, before any thread is started.
pub fn tune() {
    if std::env::var("OST_MALLOC_DEFAULTS").is_ok_and(|v| v == "1") {
        return;
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: mallopt only sets glibc's allocator parameters; it is called
    // before any other thread exists.
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 256 * 1024);
        libc::mallopt(libc::M_ARENA_MAX, 4);
    }
}

/// The resident set in MB (/proc/self/statm), or 0.
fn resident_mb() -> f64 {
    let Ok(s) = std::fs::read_to_string("/proc/self/statm") else {
        return 0.0;
    };
    let pages: f64 = s
        .split_whitespace()
        .nth(1)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    // SAFETY: sysconf only reads a system constant.
    let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as f64;
    pages * page / (1024.0 * 1024.0)
}

/// The allocator's arenas in MB (mallinfo2): in use (chunks, their headers
/// included), free inside them (what fragmentation holds), and blocks
/// mapped on their own. Zeros where glibc's allocator isn't the one.
fn heap_mb() -> (f64, f64, f64) {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: mallinfo2 only reads the allocator's counters (taking
        // each arena's lock).
        let m = unsafe { libc::mallinfo2() };
        let mb = |b: usize| b as f64 / (1024.0 * 1024.0);
        (mb(m.uordblks), mb(m.fordblks), mb(m.hblkhd))
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    {
        (0.0, 0.0, 0.0)
    }
}

/// The allocator's memory in use, MB: its arenas' chunks plus the blocks
/// mapped on their own (decoded pictures and other large buffers), or 0
/// where glibc's allocator isn't the one. The GIF harness check
/// (PerfTest.qml `gifs`, TASK-0575) measures what playing a GIF keeps.
pub fn heap_in_use_mb() -> f64 {
    let (used, _, mapped) = heap_mb();
    used + mapped
}

/// Hand the allocator's free pages back to the system, in the background.
/// `why` names the occasion in the debug line.
pub fn trim(why: &str) {
    if RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    let why = why.to_owned();
    let spawned = std::thread::Builder::new()
        .name("ost-mem-trim".into())
        .spawn(move || {
            let before = resident_mb();
            #[cfg(all(target_os = "linux", target_env = "gnu"))]
            // SAFETY: malloc_trim is thread-safe; it takes each arena's lock.
            unsafe {
                libc::malloc_trim(0);
            }
            let after = resident_mb();
            let (used, free, mapped) = heap_mb();
            tracing::debug!(target: TARGET, why = %why, before_mb = before.round(), after_mb = after.round(), heap_used_mb = used.round(), heap_free_mb = free.round(), mapped_mb = mapped.round(), "trim");
            RUNNING.store(false, Ordering::Release);
        });
    if spawned.is_err() {
        RUNNING.store(false, Ordering::Release);
    }
}

#[cfg(test)]
#[path = "mem_trim_tests.rs"]
mod tests;
