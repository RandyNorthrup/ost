// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! OST desktop: a native Qt 6 / QML client on the OST engine.

// Coverage runs (.github/workflows/coverage.yml) set `ost_coverage` and
// leave test code out of the measurement with `coverage(off)`.
#![cfg_attr(ost_coverage, feature(coverage_attribute))]
// Memory safety (docs/security/unsafe-audit.md): every unsafe operation
// sits in its own `unsafe {}` with a `// SAFETY:` comment saying why it is
// sound, also inside an `unsafe fn`.
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(clippy::undocumented_unsafe_blocks)]

mod account_files;
mod account_restart;
mod audio_start;
mod avatars;
mod backend;
mod better_together;
#[cfg(feature = "test-harness")]
mod box_pictures_test;
#[cfg(test)]
mod call_slot_scopes;
mod cameo_feed;
mod camera_feed;
#[cfg(test)]
mod cargo_profile_dir;
mod clip_edit;
mod clip_frames;
mod clip_mask;
mod compose_pictures;
mod desktop_dnd;
mod device_lists;
mod device_slot;
mod draft_deletes;
mod edit_drafts;
mod event_forms_kept;
mod failed_actions;
mod ffi;
#[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
mod harness_config;
#[cfg(any(test, feature = "test-harness"))]
mod harness_hold;
mod held;
mod help_bundle;
mod hfp_calls;
mod ka_sandbox;
mod key_typer;
mod launcher_badge;
mod link_gate;
mod load_failure;
mod lock_watch;
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod log_lint_tests;
mod loopback_ws;
mod meeting_palette;
mod mem_trim;
mod message_bus;
#[cfg(feature = "test-harness")]
mod net_guard_test;
mod net_state;
mod notify_bus;
mod open_timing;
mod own_sounds;
mod pdf_child;
mod pdf_pages;
mod pdf_protocol;
mod player_proxy;
mod presence_watch;
#[cfg(test)]
mod qml_cache_key;
#[cfg(test)]
mod qml_list;
mod qt_env;
mod report_files;
mod restart_fds;
mod rich_text;
mod room_ble;
mod room_host;
mod room_remote;
mod scheduled_cancels;
mod settings_search;
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod sign_out_ask_tests;
mod silent_bus;
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod source_scan_tests;
mod sp_session;
mod style_my_room;
mod teams_link;
mod timeline_cache;
mod tray;
mod user_actions;
mod video_effects;
mod video_item;
#[cfg(feature = "test-harness")]
mod video_item_test;
mod video_pace;
mod web_gpu;
mod web_sso;
#[cfg(feature = "test-harness")]
mod websso_redirect_test;
mod window_tool;
mod work_area;
mod work_location;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use tracing_subscriber::EnvFilter;

unsafe extern "C" {
    /// Answer a screen reader's press on items made into buttons by hand
    /// (src/a11ypress.cpp, TASK-1225).
    fn ost_install_a11y_press();
    /// The graphics API Qt WebEngine needs, as QtWebEngineQuick::initialize()
    /// sets it (src/webengine.cpp; Qt WebEngine itself is loaded when a web
    /// page is first shown).
    fn ost_webengine_initialize();
    /// Opaque windows ask for no alpha channel (src/native.cpp, TASK-0860).
    fn ost_opaque_surfaces();
    /// Qt WebEngine's libraries opened on the calling thread (its QML
    /// plugin, at Qt's QML path), ahead of the silent renewal; true once
    /// they are (src/webengine.cpp).
    fn ost_webengine_preload() -> bool;
    /// OST Sans for web pages' "Segoe UI" where Segoe UI isn't installed:
    /// its files in OST's cache folder, added to fontconfig's current
    /// configuration with an alias (src/webengine.cpp, TASK-0975). The
    /// faces added, 0 with Segoe UI installed, -1 without fontconfig, -2
    /// when the cache folder can't be written, -3 when fontconfig refused
    /// them.
    #[cfg(target_os = "linux")]
    fn ost_webengine_fonts() -> i32;
    /// Quitting, before the QML engine goes: pending deleteLater()s done,
    /// the web views counted and the web profiles (their pages with them)
    /// closed (src/webengine.cpp).
    fn ost_quit_web_begin(
        engine: *mut core::ffi::c_void,
        views: *mut core::ffi::c_int,
        profiles: *mut core::ffi::c_int,
    );
    /// Quitting, after the QML engine went and before the application
    /// goes: the web views still there are deleted; returns how many.
    fn ost_quit_web_finish() -> core::ffi::c_int;
    // src/native.cpp: SIGTERM, SIGINT and SIGHUP end the event loop as
    // Quit does (TASK-0864); false if the pipe couldn't be made.
    fn ost_quit_on_signals() -> bool;
    /// Whether a quit signal came (src/native.cpp, TASK-1202).
    fn ost_quit_signal_seen() -> bool;
    /// Qt Multimedia's audio devices made, on the GUI thread; the number
    /// of speakers, or -1 (src/native.cpp, TASK-1202).
    fn ost_first_audio_devices() -> core::ffi::c_int;
    /// Development: load QML from a directory (src/native.cpp).
    #[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
    fn ost_dev_qml_dir(engine: *mut core::ffi::c_void, dir: *const core::ffi::c_char);
    /// Development: Qt's QML debugging services for qmlprofiler
    /// (src/native.cpp).
    #[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
    fn ost_enable_qml_debugging();
    /// Development: a crash writes the native and QML stacks to stderr
    /// (src/native.cpp).
    #[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
    fn ost_install_crash_trace(engine: *mut core::ffi::c_void);
    /// A top-level QML file that doesn't load is reported to
    /// `load_failure::ost_load_failed` and quits the event loop at once with
    /// [`load_failure::STATUS`] (src/native.cpp, TASK-1136, TASK-1137).
    fn ost_quit_on_load_failure(engine: *mut core::ffi::c_void);
    /// FluentIcon's pictures, "image://fluent/…" (src/native.cpp).
    fn ost_add_icon_provider(engine: *mut core::ffi::c_void);
    /// A PDF's pages, "image://pdfpage/…" (src/pdfpages.cpp).
    fn ost_add_pdf_provider(engine: *mut core::ffi::c_void);
    /// Drop QQmlApplicationEngine's file selector, whose URL interceptor
    /// checks every QML file for "+selector" variants (src/native.cpp).
    fn ost_drop_file_selector(engine: *mut core::ffi::c_void);
    /// Note the time of each user input, for mem_trim's working-set trim
    /// (src/native.cpp).
    fn ost_install_input_watch();
    /// Report Ctrl's next press once, or stop (src/native.cpp).
    pub(crate) fn ost_watch_ctrl(on: bool);
    /// The QML engine's network guard (local resources only) and rich
    /// text's file guard, with OST's own folders (newline-separated;
    /// src/netguard.cpp).
    fn ost_install_net_guard(engine: *mut core::ffi::c_void, roots: *const core::ffi::c_char);
    /// Whether the network guard lets QML read a URL: a local resource
    /// (src/netguard.cpp; for tests).
    #[cfg_attr(not(test), allow(dead_code))]
    fn ost_net_local(url: *const core::ffi::c_char) -> bool;
    /// The message boxes that wait for a picture ask for it again
    /// (src/netguard.cpp; GUI thread).
    pub(crate) fn ost_rich_pictures_landed();
    /// Qt's and QML's messages to [`ost_qt_message`] (src/native.cpp).
    fn ost_install_qt_message_handler();
}

/// The folders rich text may show local pictures from: OST's cache (cached
/// pictures, emoticons, pasted pictures) and its runtime folder (stock
/// images), and in development the checkout's assets next to OST_QML_DIR.
fn net_guard_roots() -> std::ffi::CString {
    let mut roots = vec![backend::cache_base()];
    roots.extend(teams_cli::private_fs::runtime_dir());
    #[cfg(feature = "test-harness")]
    if let Some(dir) = std::env::var_os("OST_QML_DIR").filter(|d| !d.is_empty()) {
        roots.push(std::path::PathBuf::from(dir).join("..").join("assets"));
    }
    let joined = roots
        .iter()
        .filter_map(|p| p.to_str())
        .filter(|p| !p.contains('\n'))
        .collect::<Vec<_>>()
        .join("\n");
    std::ffi::CString::new(joined).unwrap_or_default()
}

/// Ctrl went down while watched (src/native.cpp's input watch, on the GUI
/// thread): the window warms Qt WebEngine for a web app on Ctrl+1 … 9.
#[unsafe(no_mangle)]
pub extern "C" fn ost_ctrl_pressed() {
    ffi::guard("ost_ctrl_pressed", (), backend::request_ctrl_pressed);
}

/// HTML pasted or dropped into a rich editor (src/netguard.cpp), as OST's
/// sanitizer leaves it (`teams_cli::html_safe::sanitize`: no pictures
/// from elsewhere, scripts, styles sheets, handlers or unsafe links),
/// written to `out` in UTF-8; its length is returned (larger than `cap`:
/// nothing was written, call again with that much room).
///
/// # Safety
/// `html` is null or NUL-terminated; `out` has `cap` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ost_sanitize_pasted_html(
    html: *const core::ffi::c_char,
    out: *mut core::ffi::c_char,
    cap: usize,
) -> usize {
    ffi::guard("ost_sanitize_pasted_html", 0, || {
        if html.is_null() {
            return 0;
        }
        // SAFETY: the caller's contract: non-null (checked), NUL-terminated
        // and alive for the call.
        let html = unsafe { std::ffi::CStr::from_ptr(html) }.to_string_lossy();
        let clean = teams_cli::html_safe::sanitize(&html);
        if clean.len() <= cap && !out.is_null() {
            // SAFETY: `out` has `cap` writable bytes (the caller's
            // contract) and `clean` fits; the two don't overlap (`clean` is
            // ours).
            unsafe {
                std::ptr::copy_nonoverlapping(clean.as_ptr(), out.cast::<u8>(), clean.len());
            }
        }
        clean.len()
    })
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod paste_tests {
    fn sanitized(html: &str, cap: usize) -> (usize, String) {
        let c = std::ffi::CString::new(html).unwrap();
        let mut out = vec![0u8; cap];
        // SAFETY: a NUL-terminated string and `cap` writable bytes, alive
        // for the call.
        let n =
            unsafe { super::ost_sanitize_pasted_html(c.as_ptr(), out.as_mut_ptr().cast(), cap) };
        out.truncate(n.min(cap));
        (n, String::from_utf8(out).unwrap())
    }

    /// Pasted HTML keeps its text, formatting and links, but no picture
    /// from elsewhere, script or handler (Q25 round 5 #9).
    #[test]
    fn pasted_html_goes_through_the_sanitizer() {
        let html = r#"<html><head><style>p{}</style></head><body><!--StartFragment--><p onclick="x()"><b>Hi</b> <a href="https://example.com/">there</a><img src="https://tracker.example/p.png" alt="logo"><img src="file:///etc/passwd"><script>evil()</script></p><!--EndFragment--></body></html>"#;
        let (n, out) = sanitized(html, 4096);
        assert_eq!(n, out.len());
        assert!(out.contains("<b>Hi</b>"), "{out}");
        assert!(
            out.contains(r#"<a href="https://example.com/">there</a>"#),
            "{out}"
        );
        for gone in [
            "tracker.example",
            "file:",
            "onclick",
            "evil",
            "<style",
            "<script",
        ] {
            assert!(!out.contains(gone), "{gone}: {out}");
        }
        // Too little room: the length to ask with, nothing written.
        let (needed, short) = sanitized(html, 4);
        assert_eq!(needed, n);
        assert!(short.bytes().all(|b| b == 0));
        // No HTML at all.
        // SAFETY: a null pointer is allowed and writes nothing.
        let none =
            unsafe { super::ost_sanitize_pasted_html(std::ptr::null(), std::ptr::null_mut(), 0) };
        assert_eq!(none, 0);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod net_guard_tests {
    fn local(url: &str) -> bool {
        let c = std::ffi::CString::new(url).unwrap();
        // SAFETY: a NUL-terminated string alive for the call; the C++ only
        // parses it.
        unsafe { super::ost_net_local(c.as_ptr()) }
    }

    /// The QML engine reads local resources only and reaches no host: not
    /// Teams' own, and not through Qt's other schemes that connect.
    #[test]
    fn the_engine_reaches_no_host() {
        for u in [
            "https://statics.teams.cdn.office.net/evergreen-assets/a.png",
            "https://teams.public.onecdn.static.microsoft/evergreen-assets/b.svg",
            "https://tflteams.public.onecdn.static.microsoft/c.webp",
            "https://res.public.onecdn.static.microsoft/files/d.png",
            "https://res.cdn.office.net/teamsappdata/e.png",
            "https://res-1.cdn.office.net/assets/fluentui-react-icons/2.0.226/Add/Add.json",
            "https://evil.example/a.png",
            "http://evil.example/a.png",
            "HTTPS://evil.example/a.png",
            "https://127.0.0.1/a.png",
            "https://localhost/a.png",
            "https://[::1]/a.png",
            "https:///a.png",
            "preconnect-https://evil.example",
            "preconnect-http://evil.example",
            "unix+http://run/a.sock",
            "local+http://run/a.sock",
            "ftp://evil.example/a.png",
            "a.png",
            "",
        ] {
            assert!(!local(u), "{u}");
        }
        for u in [
            "file:///home/u/.cache/ost/a.png",
            "qrc:/qt/qml/com/ost/desktop/assets/a.svg",
            "data:image/png;base64,iVBORw0K",
        ] {
            assert!(local(u), "{u}");
        }
    }
}

/// Where Qt's and QML's own messages go (console.log/warn in QML, Qt's
/// warnings), as Qt formats them ("qml: …"): to stderr like OST's other
/// logs, redacted as they are first ([`teams_cli::redact`],
/// [`stderr_level`]).
///
/// Qt calls it on whichever thread logs; everything here is thread-safe
/// (redaction is pure, stderr is locked).
///
/// # Safety
/// `text` is null or points to `len` readable bytes for the call
/// (src/native.cpp's handler passes a QByteArray's data and size).
/// `kind` is Qt's QtMsgType (0 debug, 1 warning, 2 critical, 3 fatal,
/// 4 info).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ost_qt_message(kind: i32, text: *const core::ffi::c_char, len: usize) {
    use std::io::Write;
    ffi::guard("ost_qt_message", (), || {
        if text.is_null() || len > isize::MAX as usize {
            return;
        }
        // The organization's policy's maxLogLevel covers Qt's and QML's
        // messages too.
        let level = match kind {
            0 => tracing::Level::DEBUG,
            4 => tracing::Level::INFO,
            1 => tracing::Level::WARN,
            _ => tracing::Level::ERROR,
        };
        if teams_cli::policy::current()
            .log_ceiling()
            .is_some_and(|ceiling| level > ceiling)
        {
            return;
        }
        // SAFETY: the caller's contract: `len` readable bytes, alive for
        // this call (and at most isize::MAX, checked).
        let bytes = unsafe { std::slice::from_raw_parts(text.cast::<u8>(), len) };
        let line = teams_cli::redact::redact(&String::from_utf8_lossy(bytes), stderr_level());
        let _ = writeln!(std::io::stderr().lock(), "{line}");
    })
}

/// What stderr keeps. A release build launched from the desktop has its
/// stderr kept by the session (systemd's journal), so it loses what
/// identifies people too, as the log file does; at a terminal, and in
/// test-harness builds (whose runs read their own output), names stay and
/// only credentials go.
fn stderr_level() -> teams_cli::redact::Level {
    use std::io::IsTerminal;
    static LEVEL: std::sync::OnceLock<teams_cli::redact::Level> = std::sync::OnceLock::new();
    *LEVEL.get_or_init(|| {
        if cfg!(feature = "test-harness") || std::io::stderr().is_terminal() {
            teams_cli::redact::Level::Secrets
        } else {
            teams_cli::redact::Level::Personal
        }
    })
}

/// OST's log file (what Help › Collect Support Files packs up):
/// `$XDG_STATE_HOME/ost/ost-desktop.log`, started afresh each run.
/// Qt WebEngine's libraries opened on a thread of their own, so the UI
/// thread doesn't read and relocate them when a web page next imports
/// QtWebEngine (the silent renewal; TASK-0492), `delay` from now. `then`
/// runs on that thread once they are open (or couldn't be).
pub fn preload_webengine(delay: std::time::Duration, then: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new()
        .name("webengine-preload".into())
        .spawn(move || {
            std::thread::sleep(delay);
            let started = std::time::Instant::now();
            // SAFETY: no arguments; dlopen and Qt's path lookup are safe on
            // any thread.
            let ok = unsafe { ost_webengine_preload() };
            tracing::info!(
                ok,
                ms = started.elapsed().as_millis() as u64,
                "Qt WebEngine preloaded"
            );
            then();
        });
}

pub fn log_path() -> std::path::PathBuf {
    // (Never the shared temp folder: `main` makes sure there is a home.)
    let dir = teams_cli::private_fs::state_dir().unwrap_or_default();
    // (A second account's profile, OST_PROFILE, logs on its own.)
    match teams_cli::config::profile() {
        Some(p) => dir.join(format!("ost-desktop-{p}.log")),
        None => dir.join("ost-desktop.log"),
    }
}

/// Start-up: a home folder to keep OST's files in (from the password
/// database when HOME isn't set; none, and OST doesn't start rather than
/// keep them in the shared temp folder), and OST's own folders made
/// owner-only (0700) at once rather than when each is first written.
fn prepare_private_folders() {
    if std::env::var_os("HOME").is_none_or(|h| h.is_empty()) {
        match teams_cli::private_fs::passwd_home() {
            // SAFETY: called first thing in `main`, before any other
            // thread exists to read the environment.
            Some(h) => unsafe { std::env::set_var("HOME", h) },
            None => {
                eprintln!(
                    "ost-desktop: no home folder (HOME is unset and the user has none); OST keeps its settings and state there"
                );
                std::process::exit(1);
            }
        }
    }
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let xdg = |var: &str, fallback: &str| {
        std::env::var_os(var)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| home.join(fallback))
            .join("ost")
    };
    let dirs = [
        teams_cli::private_fs::state_dir(),
        Some(xdg("XDG_CONFIG_HOME", ".config")),
        Some(xdg("XDG_CACHE_HOME", ".cache")),
        // Saved background pictures (video_effects, vfxpicture.cpp).
        Some(xdg("XDG_DATA_HOME", ".local/share")),
    ];
    for d in dirs.into_iter().flatten() {
        if let Err(e) = teams_cli::private_fs::create_private_dir(&d) {
            eprintln!("ost-desktop: couldn't make {} private: {e}", d.display());
        }
    }
    // Qt's own folders for OST (its picture and emoji caches, its ini
    // settings): owner-only too (TASK-0995). One the user moved and linked
    // is theirs to make: followed, then checked the same way.
    for (var, fallback) in [("XDG_CACHE_HOME", ".cache"), ("XDG_CONFIG_HOME", ".config")] {
        let base = std::env::var_os(var)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
            .filter(|b| b.is_absolute())
            .unwrap_or_else(|| home.join(fallback));
        if let Err(e) = teams_cli::private_fs::private_dirs_below_own_link(&base, &["OST"]) {
            eprintln!(
                "ost-desktop: couldn't make {}/OST private: {e}",
                base.display()
            );
        }
    }
}

/// The QML disk cache in a folder of this build's own, named by its QML and
/// JS sources (TASK-0766). Qt names a unit it compiles at run time (the
/// qml/*.mjs modules) by its qrc path and checks it only by the resource's
/// time stamp, so builds whose resources carry the same stamp would run
/// each other's compiled code; in its own folder a build only reads what
/// its own sources compiled to. Other builds' folders are removed a minute
/// after start ([`remove_other_qml_caches`]), off the start-up path. A
/// QML_DISK_CACHE_PATH set from outside (the test harness, measurements)
/// is kept. Called first in `main`, before any other thread.
fn use_own_qml_cache() {
    let key = env!("OST_QML_SOURCES_KEY");
    let root = backend::cache_base().join("qmlcache");
    // One set from outside is kept; one an OST process chose (inherited when
    // a restart execs a replaced binary) is chosen again for this build.
    if let Some(set) = std::env::var_os("QML_DISK_CACHE_PATH").filter(|v| !v.is_empty())
        && !is_own_qml_cache(&root, std::path::Path::new(&set))
    {
        return;
    }
    let dir = root.join(key);
    if let Err(e) = teams_cli::private_fs::create_private_dir(&dir) {
        eprintln!(
            "ost-desktop: couldn't make {} private: {e}; QML's disk cache is off",
            dir.display()
        );
        // No folder of its own: no disk cache at all rather than a shared
        // or inherited one.
        // SAFETY: as below.
        unsafe { std::env::set_var("QML_DISABLE_DISK_CACHE", "1") };
        return;
    }
    // SAFETY: called first thing in `main` (after prepare_private_folders),
    // before any other thread exists to read the environment.
    unsafe { std::env::set_var("QML_DISK_CACHE_PATH", &dir) };
}

/// Qt Quick's scene graph without its depth buffer (`QSG_NO_DEPTH_BUFFER=1`), unless the user set
/// the variable themselves: any value is theirs. (Qt reads any non-empty value, "0" too, as "no
/// depth buffer", and an empty one as unset, so `QSG_NO_DEPTH_BUFFER=` keeps Qt's depth buffer.) With the depth buffer, a Rectangle
/// whose `border` has been read (by OST's own code, an inspector or the QML debugger) is drawn as
/// an opaque (0,0,0,0) box, black, whenever its colour goes fully transparent: QTBUG-137166,
/// reproduced on Qt 6.10.2, 6.11.2 and 6.12.1 (TASK-0877). Without it that can't happen, and it
/// cost nothing measurable: frame pacing, chat switches, startup and CPU on linuxlt's Intel GPU and
/// on llvmpipe, where it used ~7% less CPU (TASK-0877's ABBA runs, 2026-12-18 and 19). The value to
/// set, or None to leave the environment as it is.
fn qsg_depth_buffer_default(user_set: Option<&std::ffi::OsStr>) -> Option<&'static str> {
    match user_set {
        Some(_) => None,
        None => Some("1"),
    }
}

/// Applies [`qsg_depth_buffer_default`]. Called first in `main`, before any other thread and before
/// Qt reads it (the scene graph renderer, when the first window renders).
fn use_no_depth_buffer() {
    if let Some(v) = qsg_depth_buffer_default(std::env::var_os("QSG_NO_DEPTH_BUFFER").as_deref()) {
        // SAFETY: called first thing in `main`, before any other thread exists to read the
        // environment (as use_own_qml_cache).
        unsafe { std::env::set_var("QSG_NO_DEPTH_BUFFER", v) };
    }
}

/// Whether `dir` is a folder [`use_own_qml_cache`] chooses: a key folder
/// under `root` (16 hex digits), any build's.
fn is_own_qml_cache(root: &std::path::Path, dir: &std::path::Path) -> bool {
    dir.parent() == Some(root)
        && dir
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.len() == 16 && n.bytes().all(|b| b.is_ascii_hexdigit()))
}

/// Remove other builds' QML cache folders (see [`use_own_qml_cache`]), on a
/// thread of its own a minute after start, when the window is up: nothing
/// on the start-up path waits for it.
fn remove_other_qml_caches() {
    if std::env::var_os("QML_DISK_CACHE_PATH")
        .is_none_or(|d| !std::path::Path::new(&d).ends_with(env!("OST_QML_SOURCES_KEY")))
    {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("qml-cache-sweep".into())
        .spawn(|| {
            std::thread::sleep(std::time::Duration::from_secs(60));
            let key = env!("OST_QML_SOURCES_KEY");
            let Ok(entries) = std::fs::read_dir(backend::cache_base().join("qmlcache")) else {
                return;
            };
            for entry in entries.flatten() {
                let name = entry.file_name();
                let other = name.to_str().is_some_and(|n| {
                    n != key && n.len() == key.len() && n.bytes().all(|b| b.is_ascii_hexdigit())
                });
                if other {
                    let _ = std::fs::remove_dir_all(entry.path());
                }
            }
        });
    if let Err(e) = spawned {
        tracing::warn!("QML cache sweep not started: {e}");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod no_depth_buffer_tests {
    use std::ffi::OsStr;

    /// OST turns the scene graph's depth buffer off (QTBUG-137166, TASK-0877), but a value the
    /// user set, any value, is left alone (an empty one is how they keep Qt's depth buffer).
    #[test]
    fn the_depth_buffer_is_off_unless_the_user_chose() {
        assert_eq!(crate::qsg_depth_buffer_default(None), Some("1"));
        assert_eq!(crate::qsg_depth_buffer_default(Some(OsStr::new("0"))), None);
        assert_eq!(crate::qsg_depth_buffer_default(Some(OsStr::new("1"))), None);
        assert_eq!(crate::qsg_depth_buffer_default(Some(OsStr::new(""))), None);
    }
}
#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod qt_audio_ban_tests {
    /// TASK-1202: Qt's PulseAudio backend (Qt's choice on a PulseAudio
    /// system, or the user's with QT_AUDIO_BACKEND=pulseaudio) aborts the
    /// process when an audio sink or source starts while the sound server
    /// restarts (libpulse's assertion in pa_context_get_state: the context
    /// manager dropped its context). OST plays its rings and notifications'
    /// sounds itself (own_sounds.rs), and what Qt plays goes through
    /// MediaPlayer, which doesn't reach it; so no Qt audio sink, source,
    /// audio input or sound effect in OST's code.
    #[test]
    fn no_qt_audio_sink_or_source_in_ost() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let banned: Vec<String> = ["AudioSink", "AudioSource", "AudioInput", "SoundEffect"]
            .iter()
            .flat_map(|n| [format!("Q{n}"), format!("{n} {{"), format!("{n}{{")])
            .collect();
        let mut seen = 0;
        for (dir, exts) in [("src", &["rs", "cpp", "h"][..]), ("qml", &["qml"][..])] {
            for e in std::fs::read_dir(root.join(dir)).unwrap().flatten() {
                let path = e.path();
                if !path
                    .extension()
                    .is_some_and(|x| exts.iter().any(|w| x == *w))
                {
                    continue;
                }
                seen += 1;
                let src = std::fs::read_to_string(&path).unwrap();
                // (Not comments, nor tests: a test may name one it checks for.)
                let code = src.split("#[cfg(test)]").next().unwrap_or("");
                for line in code.lines().filter(|l| !l.trim_start().starts_with("//")) {
                    for b in &banned {
                        assert!(!line.contains(b.as_str()), "{}: {line}", path.display());
                    }
                }
            }
        }
        assert!(seen > 100, "{seen}");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod qt_env_tests {
    use crate::qt_env::{SYSTEM_QT_VARS, restore, take};
    use std::collections::HashMap;
    use std::ffi::OsString;

    /// Every variable that's set is taken out and kept with its value; the
    /// rest, and the ones not set, stay as they are.
    #[test]
    fn the_system_qt_variables_are_taken_out_and_kept() {
        let mut env: HashMap<String, OsString> = [
            ("QT_PLUGIN_PATH", "/usr/lib/x86_64-linux-gnu/qt6/plugins"),
            ("QML2_IMPORT_PATH", "/usr/lib/x86_64-linux-gnu/qt6/qml"),
            (
                "QTWEBENGINEPROCESS_PATH",
                "/usr/lib/qt6/libexec/QtWebEngineProcess",
            ),
            ("QT_QPA_PLATFORMTHEME", "kde"),
            ("LD_LIBRARY_PATH", "/opt/x"),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), OsString::from(v)))
        .collect();
        let before = env.clone();
        let removed = std::cell::RefCell::new(Vec::new());
        let kept = take(
            |k| env.get(k).cloned(),
            |k| removed.borrow_mut().push(k.to_string()),
        );
        for k in removed.borrow().iter() {
            env.remove(k);
        }
        assert_eq!(
            kept.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
            [
                "QT_PLUGIN_PATH",
                "QML2_IMPORT_PATH",
                "QTWEBENGINEPROCESS_PATH"
            ]
        );
        assert_eq!(kept[0].1, before["QT_PLUGIN_PATH"]);
        for k in SYSTEM_QT_VARS {
            assert!(!env.contains_key(k), "{k} is still set");
        }
        assert_eq!(env["QT_QPA_PLATFORMTHEME"], "kde");
        assert_eq!(env["LD_LIBRARY_PATH"], "/opt/x");
    }

    /// The covered set: every variable that points a Qt at another Qt's
    /// plugins, QML or Qt WebEngine, and not LD_LIBRARY_PATH.
    #[test]
    fn the_covered_variables() {
        for k in [
            "QT_PLUGIN_PATH",
            "QT_QPA_PLATFORM_PLUGIN_PATH",
            "QML_IMPORT_PATH",
            "QML2_IMPORT_PATH",
            "QTWEBENGINEPROCESS_PATH",
            "QTWEBENGINE_RESOURCES_PATH",
            "QTWEBENGINE_LOCALES_PATH",
        ] {
            assert!(SYSTEM_QT_VARS.contains(&k), "{k}");
        }
        assert!(!SYSTEM_QT_VARS.contains(&"LD_LIBRARY_PATH"));
    }

    /// The audio start guard's restart keeps this start's arguments (its
    /// link and --autostart among them), the user's Qt variables, and the
    /// account restart's mark only when this start is that restart
    /// (TASK-1202 after TASK-1153); the next attempt's marker always.
    #[test]
    fn the_audio_restart_keeps_the_arguments_and_the_account_restarts_mark() {
        use std::ffi::OsStr;
        let kept = vec![("QT_PLUGIN_PATH", OsString::from("/usr/lib/qt6/plugins"))];
        let link = "msteams:/l/chat/0/0";
        let start_args: Vec<OsString> = ["--x", link, super::AUTOSTART_FLAG]
            .map(OsString::from)
            .to_vec();
        let start = super::audio_start::Start::for_tests(1);
        // (A refused sign-in's restart, its window hidden: the whole value
        // goes on, the window part too.)
        let refused = super::account_restart::Restart {
            reason: super::account_restart::Reason::NeedsUser { personal: false },
            window: super::account_restart::Window::Hidden,
        };
        for restarted in [Some(refused), None] {
            let cmd = super::audio_restart_command(
                "/opt/ost/ost".into(),
                &start_args,
                &start,
                &kept,
                restarted,
            );
            assert_eq!(cmd.get_program(), "/opt/ost/ost");
            assert_eq!(
                cmd.get_args().collect::<Vec<_>>(),
                ["--x", link, super::AUTOSTART_FLAG]
            );
            let envs: HashMap<_, _> = cmd.get_envs().collect();
            assert_eq!(
                envs[OsStr::new(super::audio_start::MARKER)],
                Some(OsStr::new("2"))
            );
            assert_eq!(
                envs[OsStr::new("QT_PLUGIN_PATH")],
                Some(OsStr::new("/usr/lib/qt6/plugins"))
            );
            let value = restarted.map(|r| r.env_value());
            assert_eq!(
                envs.get(OsStr::new(super::account_restart::RESTART_ENV)),
                value
                    .as_ref()
                    .map(|v| Some(OsStr::new(v.as_str())))
                    .as_ref(),
                "restarted: {restarted:?}"
            );
            assert!(!envs.contains_key(OsStr::new(super::audio_start::HANDED_OVER)));
        }
        // And the account restart's command never sets the audio guard's
        // variables (they're out of the environment it inherits).
        let args: Vec<String> = ["--x".to_string()].to_vec();
        let cmd = super::restart_command("/opt/ost/ost".into(), &args, None, &kept);
        assert!(
            cmd.get_envs()
                .all(|(k, _)| k != OsStr::new(super::audio_start::MARKER)
                    && k != OsStr::new(super::audio_start::HANDED_OVER))
        );
    }

    /// Save and restart starts OST again with the user's values back (its
    /// shield keeps them again), without the link or --autostart.
    #[test]
    fn a_restart_gets_the_users_values_back() {
        let kept = vec![
            ("QT_PLUGIN_PATH", OsString::from("/usr/lib/qt6/plugins")),
            ("QML_IMPORT_PATH", OsString::from("/usr/lib/qt6/qml")),
        ];
        let link = "msteams:/l/chat/0/0";
        let args: Vec<String> = ["--x", link, super::AUTOSTART_FLAG]
            .map(String::from)
            .to_vec();
        let cmd = super::restart_command("/opt/ost/ost".into(), &args, Some(link), &kept);
        assert_eq!(cmd.get_program(), "/opt/ost/ost");
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["--x"]);
        let envs: HashMap<_, _> = cmd.get_envs().collect();
        assert_eq!(envs.len(), 2);
        assert_eq!(
            envs[std::ffi::OsStr::new("QT_PLUGIN_PATH")],
            Some(std::ffi::OsStr::new("/usr/lib/qt6/plugins"))
        );
        assert_eq!(
            envs[std::ffi::OsStr::new("QML_IMPORT_PATH")],
            Some(std::ffi::OsStr::new("/usr/lib/qt6/qml"))
        );
    }

    /// A program OST starts gets the user's values back.
    #[test]
    fn a_child_gets_the_users_values_back() {
        let kept = vec![("QT_PLUGIN_PATH", OsString::from("/usr/lib/qt6/plugins"))];
        let mut cmd = std::process::Command::new("xdg-open");
        restore(&mut cmd, &kept);
        let envs: Vec<_> = cmd.get_envs().collect();
        assert_eq!(
            envs,
            [(
                std::ffi::OsStr::new("QT_PLUGIN_PATH"),
                Some(std::ffi::OsStr::new("/usr/lib/qt6/plugins"))
            )]
        );
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod cargo_profile_dir_tests {
    use crate::cargo_profile_dir::profile_dir;
    use std::path::Path;

    /// The profile folder is the one above the nearest `build`: cargo's
    /// older layout, its newer one (cargo 1.100 and later, TASK-1199), with
    /// a --target triple, and under a target folder whose own path has a
    /// `build` further up (Flatpak's /run/build).
    #[test]
    fn the_folder_above_the_nearest_build_in_both_layouts() {
        for (out, profile) in [
            (
                "/home/u/ost/target/release/build/ost-desktop-6f0c8bedad30fa40/out",
                "/home/u/ost/target/release",
            ),
            (
                "/home/u/ost/target/release/build/ost-desktop/6f0c8bedad30fa40/out",
                "/home/u/ost/target/release",
            ),
            (
                "/home/u/ost/target/x86_64-unknown-linux-gnu/debug/build/ost-desktop/6f0c8bedad30fa40/out",
                "/home/u/ost/target/x86_64-unknown-linux-gnu/debug",
            ),
            (
                "/run/build/ost/target/release/build/ost-desktop/6f0c8bedad30fa40/out",
                "/run/build/ost/target/release",
            ),
            (
                "/run/build/ost/target/release/build/ost-desktop-6f0c8bedad30fa40/out",
                "/run/build/ost/target/release",
            ),
        ] {
            assert_eq!(profile_dir(Path::new(out)), Ok(Path::new(profile)), "{out}");
        }
    }

    /// Without a `build` above OUT_DIR there is no answer, and the error
    /// says which OUT_DIR: build.rs stops rather than put the plugin
    /// somewhere else.
    #[test]
    fn no_build_folder_is_an_error() {
        let e = profile_dir(Path::new("/home/u/ost/out/ost-desktop/out")).unwrap_err();
        assert!(e.contains("/home/u/ost/out/ost-desktop/out"), "{e}");
        assert!(e.contains("no folder named build"), "{e}");
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod qml_cache_key_tests {
    use crate::qml_cache_key::{key, sources};

    /// The compiled-in key is the one the sources on disk give: build.rs
    /// reran for every edit, so a changed .mjs gets a folder of its own.
    #[test]
    fn the_compiled_in_key_is_the_one_of_the_sources() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml");
        let files = sources(&dir).expect("read qml/");
        assert!(
            files.iter().any(|(p, _)| p.ends_with(".mjs")),
            "the .mjs modules are part of the key"
        );
        assert_eq!(key(&files), env!("OST_QML_SOURCES_KEY"));
    }

    /// A folder an earlier OST process chose (a restart into a replaced
    /// binary inherits it) is recognised and chosen again; one set from
    /// outside isn't.
    #[test]
    fn an_inherited_key_folder_is_chosen_again() {
        let root = std::path::Path::new("/home/u/.cache/ost/qmlcache");
        assert!(crate::is_own_qml_cache(
            root,
            &root.join("0123456789abcdef")
        ));
        assert!(!crate::is_own_qml_cache(
            root,
            std::path::Path::new("/tmp/measure-qml")
        ));
        assert!(!crate::is_own_qml_cache(root, &root.join("notakey")));
        assert!(!crate::is_own_qml_cache(
            root,
            &root.join("0123456789abcdef").join("x")
        ));
    }

    /// A changed file, a renamed one or a moved byte gives another key.
    #[test]
    fn any_change_to_the_sources_gives_another_key() {
        let base = vec![
            ("a.mjs".to_string(), b"export const x = 1".to_vec()),
            ("b.qml".to_string(), b"Item {}".to_vec()),
        ];
        let edited = vec![
            ("a.mjs".to_string(), b"export const x = 2".to_vec()),
            base[1].clone(),
        ];
        let renamed = vec![("c.mjs".to_string(), base[0].1.clone()), base[1].clone()];
        // The same bytes split differently between path and content.
        let shifted = vec![
            ("a.mjsx".to_string(), b"port const x = 1".to_vec()),
            base[1].clone(),
        ];
        let k = key(&base);
        assert_eq!(k, key(&base.clone()));
        for other in [&edited, &renamed, &shifted] {
            assert_ne!(k, key(other));
        }
        assert_eq!(k.len(), 16);
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod qml_list_tests {
    use crate::qml_list::{error, unlisted};

    /// A .qml or .js file that no list has is reported; a listed one, an
    /// .mjs module, another kind of file and an editor's lock file aren't.
    #[test]
    fn only_an_unlisted_qml_or_js_file_is_reported() {
        let names = [
            "Main.qml",
            "SearchCarousel.qml",
            "chat_nav.js",
            "helper.js",
            "text_format.mjs",
            "README.md",
            ".#Main.qml",
            "HarnessMode_x.qml",
        ];
        let found = unlisted(names, |rel| {
            matches!(
                rel,
                "qml/Main.qml" | "qml/chat_nav.js" | "qml/HarnessMode_x.qml"
            )
        });
        assert_eq!(found, ["qml/SearchCarousel.qml", "qml/helper.js"]);
        assert!(unlisted(["Main.qml", "chat_nav.js"], |_| true).is_empty());
    }

    /// The build error names each file, the list to add it to, and the
    /// harness list for a test-harness-only file.
    #[test]
    fn the_error_names_each_file_and_its_list() {
        let e = error(&[
            "qml/SearchCarousel.qml".to_string(),
            "qml/helper.js".to_string(),
        ]);
        assert!(
            e.contains("desktop/qml/SearchCarousel.qml: add \"qml/SearchCarousel.qml\" to `qml` in desktop/build.rs"),
            "{e}"
        );
        assert!(
            e.contains("desktop/qml/helper.js: add \"qml/helper.js\""),
            "{e}"
        );
        assert!(e.contains("`harness_qml`"), "{e}");
    }
}

/// The log grows to this size before the older part moves to
/// `previous_log_path`: across sessions with extended diagnostics, and
/// within one session either way (teams_cli::log_file).
const EXTENDED_LOG_LIMIT: u64 = 64 * 1024 * 1024;

/// The older half of the log.
pub fn previous_log_path() -> std::path::PathBuf {
    log_path().with_extension("previous.log")
}

/// The socket a running OST listens on, so launching it again brings that
/// window back (Teams keeps a single instance).
fn instance_socket() -> Option<std::path::PathBuf> {
    backend::instance_socket_for(&teams_cli::config::profile().unwrap_or_default())
}

/// Whether this process holds the single-instance socket (bound it under
/// the instance lock): only then does it remove the socket when it quits.
static OWNS_INSTANCE_SOCKET: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// The instance lock, held for the process's life (exec and exit release
/// it with the descriptor).
static INSTANCE_LOCK: std::sync::OnceLock<teams_cli::private_fs::FileLock> =
    std::sync::OnceLock::new();

/// How long a launch waits for an instance that holds the lock but isn't
/// listening yet (starting up), or is leaving.
const HANDOVER_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// [`claim_instance`]'s answer.
enum Instance {
    /// The running instance took the line.
    HandedOver,
    /// This launch is the instance: it listens here, holding the lock.
    Primary(
        std::os::unix::net::UnixListener,
        Option<teams_cli::private_fs::FileLock>,
    ),
    /// Neither: run without the single-instance socket.
    Alone,
}

/// Hand `line` to the instance listening at `path`, or become it. Only the
/// holder of the instance lock (the socket's `.lock` sibling) replaces the
/// socket, so two launches at once can't both bind (each unlinking the
/// other's socket) and a launch never removes a live instance's socket.
/// A line the instance couldn't take (it was leaving) is tried again until
/// the lock frees or `wait` runs out.
fn claim_instance(path: &std::path::Path, line: &str, wait: std::time::Duration) -> Instance {
    use std::os::unix::net::{UnixListener, UnixStream};
    use teams_cli::private_fs::{FileLock, TryLock};
    let deadline = std::time::Instant::now() + wait;
    loop {
        match send_instance_line(path, line) {
            Ok(()) => return Instance::HandedOver,
            // (Nobody listening: the lock decides below.)
            Err(e) if no_listener(&e) => {}
            Err(e) => tracing::warn!("the running OST didn't take the launch: {e}"),
        }
        let lock = match FileLock::try_exclusive(path) {
            TryLock::Locked(l) => Some(l),
            // (No locking here: as before the lock, the socket alone.)
            TryLock::Unavailable => None,
            TryLock::Busy => {
                if std::time::Instant::now() >= deadline {
                    tracing::warn!(
                        "another OST holds the single-instance lock but doesn't answer: starting without it"
                    );
                    return Instance::Alone;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
                continue;
            }
        };
        // The lock is ours: whatever socket is there was left by a crash
        // (an instance's lock goes only with its process).
        if lock.is_some() && UnixStream::connect(path).is_ok() {
            // (Without a lock file system, someone else answers after all.)
            continue;
        }
        let _ = std::fs::remove_file(path);
        let Ok(listener) = UnixListener::bind(path) else {
            return Instance::Alone;
        };
        // Only this user may connect, whatever the umask made of the socket.
        if let Err(e) = owner_only_socket(path) {
            tracing::warn!("the single-instance socket couldn't be made owner-only: {e}");
            drop(listener);
            let _ = std::fs::remove_file(path);
            return Instance::Alone;
        }
        return Instance::Primary(listener, lock);
    }
}

/// One line to the instance listening at `path`, on a connection of its
/// own (the protocol's one line per connection).
fn send_instance_line(path: &std::path::Path, line: &str) -> std::io::Result<()> {
    use std::io::Write;
    let mut s = std::os::unix::net::UnixStream::connect(path)?;
    s.write_all(line.as_bytes())?;
    s.flush()
}

/// Whether `send_instance_line` failed because nobody listens at the path.
fn no_listener(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
    )
}

/// `lines` to the instance at `path`, in order, each on its own connection,
/// each tried once more after 100 ms; how many couldn't be sent.
fn send_instance_lines(path: &std::path::Path, lines: &[String]) -> usize {
    lines
        .iter()
        .filter(|l| {
            send_instance_line(path, l).is_err() && {
                std::thread::sleep(std::time::Duration::from_millis(100));
                send_instance_line(path, l).is_err()
            }
        })
        .count()
}

/// This start handed its own launch to an OST that took the instance
/// before it (a launch that waited for the lock while the start before
/// this one started OST again, TASK-1202): the lines other launches had
/// handed to that start go to the running OST too, after this start's own,
/// as the replay would have taken them, so the latest still wins. Not
/// through `claim_instance`, which could make this start the instance half
/// way (Codex on #1070).
fn pass_on_handed_over(lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let Some(path) = instance_socket() else {
        tracing::warn!(
            "audio start: {} launch(es) handed over before the restart couldn't be passed on: no instance socket",
            lines.len()
        );
        return;
    };
    match send_instance_lines(&path, lines) {
        0 => tracing::info!(
            "audio start: {} launch(es) handed over before the restart passed on to the running OST",
            lines.len()
        ),
        lost => tracing::warn!(
            "audio start: {lost} of {} launch(es) handed over before the restart couldn't be passed on to the running OST",
            lines.len()
        ),
    }
}

/// When OST is already running: ask it to show its window (and open
/// `link`, a Teams link), and return true. Otherwise return false, with the
/// socket for later launches open: they wait in it until
/// [`serve_waiting_instance`].
///
/// The protocol is one line per connection: `activate`, `open\t<thread>\t<name>`
/// (another account's hub) or `link\t<Teams link>` (TASK-0369). Only this
/// user can reach the socket (XDG_RUNTIME_DIR is theirs alone), and a link
/// is read again here (teams_link::parse) before anything uses it.
fn hand_over_to_running_instance(link: Option<&str>) -> bool {
    let Some(path) = instance_socket() else {
        return false;
    };
    let line = match link {
        Some(l) => format!("link\t{l}\n"),
        None => "activate\n".to_string(),
    };
    let listener = match claim_instance(&path, &line, HANDOVER_WAIT) {
        Instance::HandedOver => return true,
        Instance::Alone => return false,
        Instance::Primary(listener, lock) => {
            if let Some(lock) = lock {
                let _ = INSTANCE_LOCK.set(lock);
            }
            OWNS_INSTANCE_SOCKET.store(true, std::sync::atomic::Ordering::Release);
            listener
        }
    };
    if let Ok(mut l) = INSTANCE_LISTENER.lock() {
        *l = Some(listener);
    }
    false
}

/// Takes later launches from now on, where this start holds the instance
/// socket ([`hand_over_to_running_instance`]).
fn serve_waiting_instance() {
    let listener = INSTANCE_LISTENER.lock().ok().and_then(|mut l| l.take());
    if let Some(listener) = listener {
        serve_instance(listener);
    }
}

/// Lines other launches handed over before the backend started
/// (TASK-1202): kept, in order, until [`instance_lines_now`] takes them (a
/// window asked for while the start still waits for Qt's first audio
/// device list would otherwise be lost: the backend isn't there yet), or a
/// restart hands them to the OST it execs. Lines past
/// [`audio_start::HANDED_OVER_MAX`] are dropped.
struct EarlyLines {
    /// The backend started: lines are taken as they come.
    taking: bool,
    lines: Vec<String>,
    bytes: usize,
}

static EARLY_LINES: std::sync::Mutex<EarlyLines> = std::sync::Mutex::new(EarlyLines {
    taking: false,
    lines: Vec::new(),
    bytes: 0,
});

/// Connections the instance thread has accepted and not yet taken (the
/// restart's drain waits for them).
static INSTANCE_BUSY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The listening socket's descriptor (a clone): the restart's drain polls it
/// for launches waiting in its backlog.
static INSTANCE_LISTENER: std::sync::Mutex<Option<std::os::unix::net::UnixListener>> =
    std::sync::Mutex::new(None);

fn early_lines() -> std::sync::MutexGuard<'static, EarlyLines> {
    EARLY_LINES.lock().unwrap_or_else(|e| e.into_inner())
}

/// A line another launch handed over: taken now once the backend has
/// started, else kept for it ([`EarlyLines`]).
fn instance_line(line: String) {
    let mut early = early_lines();
    if early.taking {
        take_instance_line(&line);
    } else if early.bytes + line.len() <= audio_start::HANDED_OVER_MAX {
        early.bytes += line.len();
        early.lines.push(line);
    } else {
        tracing::warn!("another launch's line came while OST starts, past what is kept: dropped");
    }
}

/// The backend has started (Backend.start, on the GUI thread): the lines
/// kept while it started are taken in the order they came, and later ones
/// as they come.
pub(crate) fn instance_lines_now() {
    let mut early = early_lines();
    early.taking = true;
    let lines = std::mem::take(&mut early.lines);
    early.bytes = 0;
    if !lines.is_empty() {
        tracing::info!(
            "{} launch(es) handed over while OST started, taken now",
            lines.len()
        );
    }
    // (Under the lock: a line coming meanwhile waits, so the order holds.)
    for l in &lines {
        take_instance_line(l);
    }
}

/// One line another launch handed over: `activate`, `open\t<thread>\t<name>`
/// or `link\t<Teams link>`; anything else is ignored.
fn take_instance_line(line: &str) {
    if line.trim() == "activate" {
        tracing::info!("another launch asked for the window");
        backend::request_activate();
    } else if let Some(rest) = line.trim_end_matches(['\n', '\r']).strip_prefix("open\t") {
        // Another account's "Activity in other accounts and
        // orgs" picked one of this account's chats.
        let (thread, name) = rest.split_once('\t').unwrap_or((rest, ""));
        tracing::info!("another account's hub opened a chat here");
        backend::request_open_chat(thread.to_string(), name.to_string());
    } else if let Some(l) = line.trim_end_matches(['\n', '\r']).strip_prefix("link\t") {
        match teams_link::parse(l) {
            Some(_) => {
                tracing::info!("another launch passed a Teams link");
                backend::request_open_link(l.to_string());
            }
            None => {
                tracing::warn!("links: another launch passed a link that isn't Teams'; ignored")
            }
        }
    }
}

/// Take later launches' lines from `listener`, on a thread of its own.
fn serve_instance(listener: std::os::unix::net::UnixListener) {
    if let Ok(clone) = listener.try_clone()
        && let Ok(mut l) = INSTANCE_LISTENER.lock()
    {
        *l = Some(clone);
    }
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            INSTANCE_BUSY.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let _ = stream.set_read_timeout(Some(INSTANCE_READ_TIMEOUT));
            if let Some(line) = read_instance_line(stream) {
                instance_line(line);
            }
            INSTANCE_BUSY.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        }
    });
}

/// After the socket's path is gone (a restart): wait until the launches
/// that connected before are taken, those in the listener's backlog and
/// those being read, at most `limit`; then the lines kept so far. A launch
/// that finds no socket now waits on the instance lock (HANDOVER_WAIT,
/// longer than `limit`) and hands over to the OST the restart starts.
fn drain_instance_lines(limit: std::time::Duration) -> Vec<String> {
    use std::os::fd::AsRawFd;
    let fd = INSTANCE_LISTENER
        .lock()
        .ok()
        .and_then(|l| l.as_ref().map(|l| l.as_raw_fd()));
    let quiet = wait_until_quiet(
        || {
            fd.is_some_and(backlog_waiting)
                || INSTANCE_BUSY.load(std::sync::atomic::Ordering::SeqCst) > 0
        },
        limit,
    );
    if !quiet {
        // (A launch still writing its line, or not yet read, when the
        // drain gives up is lost with this process: said, with how many.)
        tracing::warn!(
            "audio start: {} launch(es) still being read{} at the restart: lost; those taken go along",
            INSTANCE_BUSY.load(std::sync::atomic::Ordering::SeqCst),
            if fd.is_some_and(backlog_waiting) {
                ", more waiting"
            } else {
                ""
            }
        );
    }
    early_lines().lines.clone()
}

/// Whether a connection waits in the backlog of the listening socket `fd`.
fn backlog_waiting(fd: std::os::fd::RawFd) -> bool {
    let mut p = libc::pollfd {
        fd,
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one pollfd for a descriptor this process holds open.
    (unsafe { libc::poll(&mut p, 1, 0) }) > 0 && p.revents & libc::POLLIN != 0
}

/// Wait until `waiting` says no twice 50 ms apart (a connection just
/// accepted counts as busy only a moment after it left the backlog), at
/// most `limit`; false when it never did.
fn wait_until_quiet(waiting: impl Fn() -> bool, limit: std::time::Duration) -> bool {
    let end = std::time::Instant::now() + limit;
    let mut quiet = 0;
    while quiet < 2 && std::time::Instant::now() < end {
        quiet = if waiting() { 0 } else { quiet + 1 };
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    quiet >= 2
}

/// --audio-start-await-lines=<n> (test harness): the restart waits until
/// that many lines of other launches are kept, at most `limit`, so a test
/// of the hand-over doesn't depend on how fast its launches start
/// (tools/ci/audio-start-test.sh).
#[cfg(feature = "test-harness")]
#[cfg_attr(ost_coverage, coverage(off))]
fn await_instance_lines(n: usize, limit: std::time::Duration) {
    let end = std::time::Instant::now() + limit;
    loop {
        let kept = early_lines().lines.len();
        if kept >= n {
            eprintln!("audio-start-test: {kept} launch line(s) kept before the restart");
            return;
        }
        if std::time::Instant::now() >= end {
            eprintln!(
                "audio-start-test: only {kept} of {n} launch line(s) kept after {} s: restarting without them",
                limit.as_secs()
            );
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// The single-instance socket bound again after [`release_instance_socket`]
/// when the start it was released for didn't happen (an exec that failed,
/// TASK-1202). This process still holds the instance lock, so the path is
/// free for it alone. False when it couldn't be.
fn retake_instance_socket() -> bool {
    if !OWNS_INSTANCE_SOCKET.load(std::sync::atomic::Ordering::Acquire) {
        return false;
    }
    let Some(path) = instance_socket() else {
        return false;
    };
    let _ = std::fs::remove_file(&path);
    let Ok(listener) = std::os::unix::net::UnixListener::bind(&path) else {
        return false;
    };
    if owner_only_socket(&path).is_err() {
        drop(listener);
        let _ = std::fs::remove_file(&path);
        return false;
    }
    serve_instance(listener);
    true
}

/// Remove the single-instance socket when this process is the one that
/// bound it (quitting or restarting): never another instance's.
fn release_instance_socket() {
    if OWNS_INSTANCE_SOCKET.load(std::sync::atomic::Ordering::Acquire)
        && let Some(path) = instance_socket()
    {
        let _ = std::fs::remove_file(path);
    }
}

/// [`audio_start::first_devices`] for this start: a restart execs this OST
/// with `start_args` (all of them: the link hasn't been opened yet), the
/// user's Qt variables put back as a Save and restart does, the instance
/// socket released first when this start holds it (`single`).
fn first_audio_devices(
    start: &audio_start::Start,
    start_args: &[std::ffi::OsString],
    args: &[String],
    single: bool,
) {
    // --audio-start-stall-test=<attempts>[,<seconds>]: those attempts
    // ("1", "1+2") stall that long (20 s) before the list
    // (tools/ci/audio-start-test.sh).
    #[cfg(feature = "test-harness")]
    let stall = args
        .iter()
        .find_map(|a| a.strip_prefix("--audio-start-stall-test="))
        .and_then(|v| {
            let (which, secs) = v.split_once(',').unwrap_or((v, "20"));
            let stalls = which
                .split('+')
                .any(|n| n.parse::<u32>().ok() == Some(start.attempt));
            eprintln!(
                "audio-start-test: attempt {}, fds at start: {}, marker in environment: {}, arguments: {:?}",
                start.attempt,
                start.fds.join(" "),
                if std::env::var_os(audio_start::MARKER).is_some() { "yes" } else { "no" },
                args
            );
            eprintln!(
                "audio-start-test: attempt {}, account restart: {}, handed-over variable in environment: {}, account mark in environment: {}",
                start.attempt,
                account_restart::restarted().map_or_else(|| "none".to_string(), |r| r.env_value()),
                if std::env::var_os(audio_start::HANDED_OVER).is_some() { "yes" } else { "no" },
                if std::env::var_os(account_restart::RESTART_ENV).is_some() { "yes" } else { "no" },
            );
            stalls.then(|| std::time::Duration::from_secs(secs.parse().unwrap_or(20)))
        });
    // --audio-start-exec-hold-test=<seconds>: the restart waits that long
    // right before its last look for a quit signal, as a slow drain would
    // (tools/ci/audio-start-test.sh).
    #[cfg(feature = "test-harness")]
    let drain_hold = args
        .iter()
        .find_map(|a| a.strip_prefix("--audio-start-exec-hold-test="))
        .and_then(|n| n.parse::<u64>().ok())
        .map(std::time::Duration::from_secs);
    #[cfg(feature = "test-harness")]
    let start_attempt = start.attempt;
    #[cfg(feature = "test-harness")]
    let await_lines = args
        .iter()
        .find_map(|a| a.strip_prefix("--audio-start-await-lines="))
        .and_then(|n| n.parse::<usize>().ok());
    #[cfg(not(feature = "test-harness"))]
    let _ = args;
    let restart = {
        let cmd = std::env::current_exe().map(|e| {
            audio_restart_command(
                backend::installed_path(&e),
                start_args,
                start,
                qt_env::kept(),
                account_restart::restarted(),
            )
        });
        move || -> std::io::Error {
            let mut cmd = match cmd {
                Ok(c) => c,
                Err(e) => return e,
            };
            if single {
                #[cfg(feature = "test-harness")]
                if let Some(n) = await_lines {
                    await_instance_lines(n, std::time::Duration::from_secs(60));
                }
                release_instance_socket();
                // What other launches handed over (a link, a window asked
                // for) goes to the restart: in this OST it lives only in
                // memory (Codex on #1070).
                let lines =
                    drain_instance_lines(INSTANCE_READ_TIMEOUT + std::time::Duration::from_secs(1));
                if !lines.is_empty() {
                    tracing::info!(
                        "audio start: {} launch(es) handed over go to the restart",
                        lines.len()
                    );
                }
                cmd = audio_start::with_handed_over(cmd, &lines);
            }
            // A quit signal during the drain (up to a few seconds; the
            // guard asked before it): no new OST for a session that is
            // logging out. OST is ending: the stuck-quit guard ends it if
            // the main thread stays in the list. (A signal in the
            // microseconds between this look and the exec still starts it
            // again; the new start then takes the next one.)
            #[cfg(feature = "test-harness")]
            if let Some(d) = drain_hold {
                eprintln!(
                    "audio-start-test: attempt {} holds {} s before the exec",
                    start_attempt,
                    d.as_secs()
                );
                std::thread::sleep(d);
            }
            // SAFETY: reads an atomic flag the signal handler sets.
            if unsafe { ost_quit_signal_seen() } {
                return audio_start::quit_requested();
            }
            let err = restart_fds::exec(cmd);
            // (Not started again: the socket back, or a second launch would
            // start a second OST.)
            if single {
                if retake_instance_socket() {
                    tracing::info!("audio start: the single-instance socket taken back");
                } else {
                    tracing::warn!(
                        "audio start: the single-instance socket couldn't be taken back; another launch starts a second OST"
                    );
                }
            }
            err
        }
    };
    audio_start::first_devices(
        start.attempt,
        || {
            #[cfg(feature = "test-harness")]
            if let Some(d) = stall {
                eprintln!(
                    "audio-start-test: attempt {} stalls {} s",
                    start.attempt,
                    d.as_secs()
                );
                std::thread::sleep(d);
            }
            // SAFETY: on the main (GUI) thread, the application made.
            unsafe { ost_first_audio_devices() }
        },
        // SAFETY: reads an atomic flag the signal handler sets.
        || unsafe { ost_quit_signal_seen() },
        restart,
        || {
            notify_bus::show_now(
                notify_bus::Toast::new(audio_start::NOTICE_SUMMARY, audio_start::NOTICE_BODY),
                std::time::Duration::from_secs(5),
            )
        },
        notify_bus::withdraw_now,
    );
}

/// Make the socket at `path` reachable by its owner only (0600).
fn owner_only_socket(path: &std::path::Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

/// What `ost-desktop --help` prints.
const USAGE: &str = "\
Usage: ost-desktop [OPTION] [TEAMS-LINK]

OST, a desktop client for Microsoft Teams. Started without options, it
opens its window (or brings back the one already running).

A Teams link (a meeting's join link, msteams:/l/..., or another
https://teams.microsoft.com/l/... link) opens in OST: a meeting's link
shows its pre-join screen. Only Teams links are taken.

Options:
  -h, --help       Show this help and exit
  -V, --version    Show the version and exit
      --room       Run as a Teams Rooms device (also OST_ROOM=1)
      --print-policy  Show the organization's policy in force
                   (/etc/ost/policy.json) and exit
      --check-web  Load a local page in Qt WebEngine and exit: 0 if it
                   works (for checking an installed package)

Environment:
  OST_PROFILE=<name>   Use another signed-in account's profile, side by side
  OST_NO_KEYRING=1     Keep tokens in a file only you can read (0600) instead
                       of the system keyring (weaker; without a keyring and
                       without this, the sign-in lasts until OST quits)
  OST_SYSTEM_FRAME=1   Use the desktop's own window frame

More in docs/desktop.md.
";

/// Qt's own options a desktop session may pass (`-session` from session
/// managers restoring apps), with whether each takes a value.
#[cfg_attr(feature = "test-harness", allow(dead_code))]
const QT_OPTIONS: &[(&str, bool)] = &[
    ("-platform", true),
    ("-platformtheme", true),
    ("-style", true),
    ("-session", true),
    ("-display", true),
    ("-qwindowgeometry", true),
    ("-qwindowtitle", true),
    ("-reverse", false),
];

/// The flag Auto-start OST's entry starts OST with: Teams' "Open
/// application in background" then keeps the window in the tray.
const AUTOSTART_FLAG: &str = "--autostart";

/// The packaging checks' flag (TASK-0794): a local page in Qt WebEngine and a
/// script run in it (src/check_web.qml), then exit 0, or 1 when it fails.
/// Without it, a package missing Qt WebEngine's helper process, resources or
/// locales starts fine and aborts only at its first web page.
const CHECK_WEB_FLAG: &str = "--check-web";
/// The run's quit restarts OST once (tools/ci/audio-start-test.sh).
#[cfg(feature = "test-harness")]
const RESTART_TEST_FLAG: &str = "--restart-test";

/// Theme.qml's modes: a harness run's --theme=<mode> (Main.qml's
/// Theme.forced) must be one of them.
const THEME_MODES: [&str; 5] = ["light", "dark", "highContrast", "classic", "system"];

/// Why a harness run won't start with its --theme (None: it will). Any other
/// value drew Light without a word (2026-12-22: a run given --theme=hc for
/// High contrast showed Light, and its pictures passed for High contrast's;
/// TASK-0675).
#[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
fn harness_theme_error(args: &[String]) -> Option<String> {
    let given = args.iter().find_map(|a| a.strip_prefix("--theme="))?;
    (!THEME_MODES.contains(&given)).then(|| {
        format!(
            "HARNESS: unknown --theme={given} (one of {})",
            THEME_MODES.join(", ")
        )
    })
}

/// Why a harness run of --style-my-room-test or --style-my-room-live won't
/// start: their Apply and save chooses a background, which writes the
/// videoBackground setting (put back at the end). Settings are kept per
/// device (desktop.json, every profile's), so they run only with a
/// settings file of their own (`OST_HARNESS_SETTINGS`, `own_settings`)
/// and in a profile of their own (`OST_PROFILE`, `profile`), never in the
/// default one (TASK-0778).
#[cfg_attr(not(feature = "test-harness"), allow(dead_code))]
fn style_my_room_test_error(
    args: &[String],
    profile: Option<&str>,
    own_settings: bool,
) -> Option<String> {
    let flag = args
        .iter()
        .find(|a| *a == "--style-my-room-test" || *a == "--style-my-room-live")?;
    if profile.is_none() {
        return Some(format!(
            "HARNESS: {flag} chooses a background: run it with OST_PROFILE=<name>, never in the default profile"
        ));
    }
    (!own_settings).then(|| {
        format!("HARNESS: {flag} chooses a background, and settings are this device's: run it with OST_HARNESS_SETTINGS=<a file of its own>")
    })
}

/// Why a build without the test harness won't start with these arguments
/// (None: it will). Only OST's own options (--help, --version, --room),
/// Qt's and one Teams link are taken; the harness's flags and positional
/// capture paths are refused, so nothing a launch passes can drive the app
/// or run script, and a link that isn't Teams' is refused too.
#[cfg_attr(feature = "test-harness", allow(dead_code))]
fn release_argument_error(args: &[String]) -> Option<String> {
    let mut i = 0;
    let mut links = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-h" | "--help" | "-V" | "--version" | "--room" | "--print-policy" | AUTOSTART_FLAG
            | CHECK_WEB_FLAG => {}
            _ if teams_link::parse(a).is_some() && links == 0 => links += 1,
            _ => match QT_OPTIONS.iter().find(|(o, _)| *o == a) {
                Some((_, true)) if i + 1 < args.len() => i += 1,
                Some((_, false)) => {}
                _ => return Some(a.to_string()),
            },
        }
        i += 1;
    }
    None
}

/// Chromium switches a release build still takes from
/// `QTWEBENGINE_CHROMIUM_FLAGS`: the graphics workarounds for a GPU or
/// driver that misdraws. Nothing that opens the web profile to another
/// program (`--remote-debugging-*`), points it elsewhere or turns off its
/// protections.
const RELEASE_CHROMIUM_FLAGS: &[&str] = &[
    "--disable-gpu",
    "--disable-gpu-compositing",
    "--disable-gpu-rasterization",
    "--enable-gpu-rasterization",
    "--ignore-gpu-blocklist",
];

/// Qt WebEngine's environment as this build takes it.
#[derive(Debug, PartialEq)]
struct WebEngineEnv {
    /// `QTWEBENGINE_REMOTE_DEBUGGING` (kept only by test-harness builds).
    remote_debugging: Option<String>,
    /// The Chromium flags kept.
    chromium_flags: String,
    /// The flags left out.
    dropped: Vec<String>,
}

/// `QTWEBENGINE_REMOTE_DEBUGGING` and `QTWEBENGINE_CHROMIUM_FLAGS` as a
/// build takes them: all of both with the test harness; otherwise no
/// debugging port and only [`RELEASE_CHROMIUM_FLAGS`].
fn webengine_env(
    harness: bool,
    remote_debugging: Option<&str>,
    chromium_flags: &str,
) -> WebEngineEnv {
    if harness {
        return WebEngineEnv {
            remote_debugging: remote_debugging.map(str::to_string),
            chromium_flags: chromium_flags.trim().to_string(),
            dropped: vec![],
        };
    }
    let (kept, dropped): (Vec<&str>, Vec<&str>) = chromium_flags
        .split_whitespace()
        .partition(|f| RELEASE_CHROMIUM_FLAGS.contains(f));
    WebEngineEnv {
        remote_debugging: None,
        chromium_flags: kept.join(" "),
        dropped: dropped.into_iter().map(str::to_string).collect(),
    }
}

/// `--version` / `--help`: print and exit before anything starts.
fn print_and_exit_for(arg: Option<&str>) -> bool {
    match arg {
        Some("-V" | "--version") => println!("ost-desktop {}", env!("CARGO_PKG_VERSION")),
        Some("-h" | "--help") => print!("{USAGE}"),
        Some("--print-policy") => {
            print!(
                "{}",
                teams_cli::policy::print_text(teams_cli::policy::loaded())
            )
        }
        _ => return false,
    }
    true
}

/// --check-web's page (src/check_web.qml) in place of Main.qml (TASK-0794).
fn load_check_web(engine: core::pin::Pin<&mut QQmlApplicationEngine>) {
    engine.load_data(
        &cxx_qt_lib::QByteArray::from(include_str!("check_web.qml")),
        &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/CheckWeb.qml"),
    );
}

/// The Teams link among the arguments (the desktop entry's `%u`).
fn link_argument(args: &[String]) -> Option<&str> {
    args.iter()
        .map(String::as_str)
        .find(|a| teams_link::parse(a).is_some())
}

/// Whether this launch keeps OST to one instance (and owns its socket): a
/// plain launch, or one with just a Teams link, Qt's own options aside
/// (`-platform wayland`, `-session …` from session restore: review M7). Test
/// runs (harness flags, capture paths) start their own, and a test-harness
/// build launched with any argument does (test labs run several at once).
fn single_instance(args: &[String]) -> bool {
    if cfg!(feature = "test-harness") && !args.is_empty() {
        // --single-instance-test: a test run that listens for other
        // launches as a plain start does (tools/ci/audio-start-test.sh).
        return (args.len() == 1 && link_argument(args).is_some())
            || args.iter().any(|a| a == "--single-instance-test");
    }
    let mut rest: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match QT_OPTIONS.iter().find(|(o, _)| *o == args[i]) {
            Some((_, true)) => i += 2,
            Some((_, false)) => i += 1,
            // (An auto-started launch is a plain one.)
            None if args[i] == AUTOSTART_FLAG => i += 1,
            None => {
                rest.push(args[i].clone());
                i += 1;
            }
        }
    }
    rest.is_empty() || (rest.len() == 1 && link_argument(&rest).is_some())
}

/// The longest line another launch may send the running OST (a Teams link
/// is far shorter), and how long it may take to send it: a client that
/// stalls or sends without end can't hold up the socket (review M7).
const INSTANCE_LINE_MAX: u64 = 16 * 1024;
const INSTANCE_READ_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(2);

/// Read another launch's one line from `stream`, within the limits above;
/// None if it didn't send a whole line in time.
fn read_instance_line(stream: impl std::io::Read) -> Option<String> {
    use std::io::BufRead;
    let mut line = String::new();
    std::io::BufReader::new(stream.take(INSTANCE_LINE_MAX))
        .read_line(&mut line)
        .ok()?;
    line.ends_with('\n').then_some(line)
}

/// A filter (Teams' Custom Filters app) is chosen in Video effects.
fn video_filter_in_use(settings: &serde_json::Map<String, serde_json::Value>) -> bool {
    settings
        .get("videoFilter")
        .and_then(|v| v.as_str())
        .is_some_and(|f| !f.trim().is_empty())
}

/// What the audio start guard's restart execs (TASK-1202): this start's
/// own arguments, all of them (its link not opened yet, --autostart kept),
/// the user's Qt variables put back, the next attempt's marker and the
/// activation tokens; and, when this start is itself an account's restart
/// (`restarted`: for another account, TASK-1153, or a refused sign-in,
/// TASK-1188), its whole value again, the window part too: it was taken out
/// of the environment first thing, and the start after would otherwise not
/// say why it asks for the sign-in, nor bring the window back as it was, nor
/// hold a refusal's restart from restarting again before a load. Nothing else of the account
/// restart's or of an earlier attempt's: their variables are out of this
/// process's environment by now.
fn audio_restart_command(
    exe: std::path::PathBuf,
    start_args: &[std::ffi::OsString],
    start: &audio_start::Start,
    kept: &[(&'static str, std::ffi::OsString)],
    restarted: Option<account_restart::Restart>,
) -> std::process::Command {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(start_args);
    qt_env::restore(&mut cmd, kept);
    if let Some(restart) = restarted {
        cmd.env(account_restart::RESTART_ENV, restart.env_value());
    }
    start.restart(cmd)
}

/// What Save and restart (and Sign out) exec: the same arguments, but not
/// the link (it was opened already) nor --autostart (a restart you asked
/// for shows the window), and the user's Qt variables that `qt_env::shield`
/// took out (`kept`) put back, so the new run's shield keeps them again for
/// the programs it starts.
fn restart_command(
    exe: std::path::PathBuf,
    args: &[String],
    link: Option<&str>,
    kept: &[(&'static str, std::ffi::OsString)],
) -> std::process::Command {
    let mut cmd = std::process::Command::new(exe);
    cmd.args(
        args.iter()
            .filter(|a| Some(a.as_str()) != link && a.as_str() != AUTOSTART_FLAG),
    );
    qt_env::restore(&mut cmd, kept);
    // The restart for another account (TASK-1153) or for a refused sign-in
    // (TASK-1188) tells the new process why, and how the window was: codes
    // only.
    if let Some(restart) = account_restart::decided() {
        cmd.env(account_restart::RESTART_ENV, restart.env_value());
    }
    cmd
}

fn main() {
    // Copilot's code-mode sandbox (TASK-0379): before anything else starts
    // (no logging, settings, tokens or Qt), so the process holds nothing.
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(ka_sandbox::CHILD_FLAG)) {
        ka_sandbox::child_main();
    }
    // The process a PDF preview's pages are drawn in, likewise (TASK-1284).
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(pdf_child::CHILD_FLAG)) {
        pdf_child::child_main();
    }
    // What OST was started with stays open over a restart, nothing else
    // does: read before OST opens anything (restart_fds.rs).
    restart_fds::note();
    // The bundled Qt (AppImage, tarball, ost-bin): no variable may point it
    // at the system's Qt, which crashed it at start; their values go back
    // to the programs OST starts. Before any thread exists (qt_env.rs).
    qt_env::shield();
    // The player reads OST's own loopback server itself, not through the
    // user's proxy; before any thread too (player_proxy.rs).
    player_proxy::except_loopback();
    // (The restart for another account, TASK-1153: its one-shot mark.)
    account_restart::take_restarted_env();
    // The allocator's limits, before any thread exists (TASK-0492).
    mem_trim::tune();
    // Sign-in errors in the desktop app's words: it signs in in its own
    // window, so they don't say "Run 'teams-cli login'" (TASK-0737).
    teams_cli::api::client::use_desktop_wording();
    prepare_private_folders();
    use_own_qml_cache();
    use_no_depth_buffer();
    // Which start this is after Qt's audio device list stalled (its marker
    // out of the environment again), and what a restart needs; before any
    // thread (TASK-1202, audio_start.rs).
    let audio_start = audio_start::take();
    let start_args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if print_and_exit_for(std::env::args().nth(1).as_deref()) {
        return;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    // A harness run's calendar changes reach OST test accounts only
    // (TASK-0841); never in a normal build.
    teams_cli::api::harness_guard::set_harness_run(teams_cli::api::harness_guard::harness_flags(
        cfg!(feature = "test-harness"),
        &args,
    ));
    // A harness run reads and writes settings in a folder of its own, never
    // the device's (TASK-1047); still the only thread.
    #[cfg(feature = "test-harness")]
    let config_isolation = match harness_config::isolate(harness_config::wanted(
        teams_cli::api::harness_guard::harness_run(),
        std::env::var_os(harness_config::CHILD_MARK),
    )) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("ost-desktop: HARNESS: {e}");
            std::process::exit(2);
        }
    };
    let check_web = args.iter().any(|a| a == CHECK_WEB_FLAG);
    // Release builds: the test harness's flags aren't there to take.
    #[cfg(not(feature = "test-harness"))]
    if let Some(arg) = release_argument_error(&args) {
        if teams_link::looks_like_link(&arg) {
            eprintln!(
                "ost-desktop: refused '{arg}': only Teams links (msteams:, https://teams.microsoft.com/..., https://teams.live.com/...) are opened"
            );
        } else {
            eprintln!(
                "ost-desktop: unrecognized option '{arg}' (test-harness flags need a build with the test-harness feature)\nTry 'ost-desktop --help' for more information."
            );
        }
        std::process::exit(2);
    }
    // A harness run's --theme: one of Theme.qml's modes, or no run.
    #[cfg(feature = "test-harness")]
    if let Some(err) = harness_theme_error(&args) {
        eprintln!("ost-desktop: {err}");
        std::process::exit(2);
    }
    #[cfg(feature = "test-harness")]
    if let Some(err) = style_my_room_test_error(
        &args,
        teams_cli::config::profile().as_deref(),
        std::env::var_os("OST_HARNESS_SETTINGS").is_some_and(|p| !p.is_empty()),
    ) {
        eprintln!("ost-desktop: {err}");
        std::process::exit(2);
    }
    // QML reads local files with XMLHttpRequest: bundled ones (qrc:/:
    // Loop's glyphs, the sticker catalog, Qt's web channel script) and the
    // emoji category pictures. All QML here is compiled into the binary, so
    // no untrusted script can use this to read files.
    // SAFETY: set first, while main is the only thread: before the
    // instance socket's listener thread (hand_over_to_running_instance),
    // Qt and the Tokio runtime start.
    unsafe { std::env::set_var("QML_XHR_ALLOW_FILE_READ", "1") };

    // Release builds: no debugging port or Chromium switches onto the
    // signed-in web profile from the environment (test-harness builds keep
    // them: the test tooling drives OST's pages through
    // QTWEBENGINE_REMOTE_DEBUGGING). Logged once the log is open.
    let mut ignored_env = Vec::new();
    #[cfg(feature = "test-harness")]
    let mut sso_redirect_servers = None;
    {
        let env = webengine_env(
            cfg!(feature = "test-harness"),
            std::env::var("QTWEBENGINE_REMOTE_DEBUGGING")
                .ok()
                .as_deref(),
            &std::env::var("QTWEBENGINE_CHROMIUM_FLAGS").unwrap_or_default(),
        );
        if env.remote_debugging.is_none()
            && std::env::var_os("QTWEBENGINE_REMOTE_DEBUGGING").is_some()
        {
            ignored_env.push("QTWEBENGINE_REMOTE_DEBUGGING".to_string());
            // SAFETY: as above, while main is the only thread.
            unsafe { std::env::remove_var("QTWEBENGINE_REMOTE_DEBUGGING") };
        }
        if !env.dropped.is_empty() {
            ignored_env.push(format!(
                "QTWEBENGINE_CHROMIUM_FLAGS {}",
                env.dropped.join(" ")
            ));
        }
        let mut flags = env.chromium_flags;
        // --websso-redirect-test: its servers' sockets, and Chromium's own
        // host mapping to them (test-harness builds; TASK-0773).
        #[cfg(feature = "test-harness")]
        if args.iter().any(|a| a == websso_redirect_test::FLAG) {
            match websso_redirect_test::bind() {
                Ok((servers, extra)) => {
                    flags = format!("{flags} {extra}").trim().to_string();
                    sso_redirect_servers = Some(servers);
                }
                Err(e) => eprintln!("WEBSSOREDIRECT FAIL no sockets: {e}"),
            }
        }
        // Teams' video filter app runs in a view nobody looks at (and keeps
        // running while OST's main window is hidden): Chromium must not
        // slow its timers or rendering then. The flags are process-wide,
        // so only when a filter is in use (review H-2): every other web
        // view keeps Chromium's background throttling. A filter first
        // chosen in this session gets them from the next start.
        if video_filter_in_use(&backend::load_settings()) {
            for f in [
                "--disable-background-timer-throttling",
                "--disable-renderer-backgrounding",
                "--disable-backgrounding-occluded-windows",
            ] {
                if !flags.contains(f) {
                    flags = format!("{flags} {f}").trim().to_string();
                }
            }
        }
        // (Still the only thread. Theirs goes on to what OST starts.)
        qt_env::set_web_flags(&flags);
    }
    // A session bus that takes connections and never answers would keep Qt
    // and PipeWire's clients, and with them the window, waiting for good:
    // asked first, with a limit, and kept from them when it is silent
    // (TASK-1349, silent_bus.rs).
    // SAFETY: as above, while main is the only thread; Qt hasn't started.
    let session_bus = unsafe { silent_bus::keep_from_waiting(silent_bus::LIMIT) };
    let link = link_argument(&args).map(str::to_string);
    let single = single_instance(&args);
    // A plain launch (no test arguments) keeps one instance; a link goes
    // to the window already running.
    if single && hand_over_to_running_instance(link.as_deref()) {
        pass_on_handed_over(&audio_start.handed_over);
        return;
    }
    // Web views that would stay blank with this graphics driver get the
    // flag that draws them (TASK-0970): decided only now that this start
    // opens a window, and before the first other thread (the instance
    // socket's, right below), as the flag goes into the environment. Logged
    // once the log is open.
    let (web_gpu_line, web_gpu_took) = web_gpu::choose(&args);
    serve_waiting_instance();
    // Opened once the window is up and signed in.
    if let Some(l) = link.clone() {
        backend::request_open_link(l);
    }
    // What other launches handed over to the start before this one, which
    // started OST again (TASK-1202): kept ahead of any that come now, and
    // taken once the backend starts, after this start's own link, so a
    // later link wins as it does without a restart.
    if !audio_start.handed_over.is_empty() {
        tracing::info!(
            "audio start: {} launch(es) handed over before the restart",
            audio_start.handed_over.len()
        );
        #[cfg(feature = "test-harness")]
        for l in &audio_start.handed_over {
            eprintln!(
                "audio-start-test: handed over before the restart: {}",
                l.split(['\t', '\n']).next().unwrap_or_default()
            );
        }
        let mut early = early_lines();
        early.bytes += audio_start
            .handed_over
            .iter()
            .map(String::len)
            .sum::<usize>();
        early
            .lines
            .splice(0..0, audio_start.handed_over.iter().cloned());
    }
    // Earlier versions' logs, at the first start of this one (TASK-0995):
    // not one another profile's OST is still writing (its socket answers,
    // or it was written in the last 10 minutes by an OST from before the
    // socket); this profile's own is never that.
    if let Some(state) = teams_cli::private_fs::state_dir() {
        let me = teams_cli::config::profile();
        let running = |p: Option<&str>| {
            if p == me.as_deref() {
                return false;
            }
            let answers = backend::instance_socket_for(p.unwrap_or_default())
                .is_some_and(|s| std::os::unix::net::UnixStream::connect(s).is_ok());
            let name = match p {
                Some(p) => format!("ost-desktop-{p}.log"),
                None => "ost-desktop.log".to_string(),
            };
            let recent = std::fs::symlink_metadata(state.join(name))
                .and_then(|m| m.modified())
                .is_ok_and(|t| {
                    t.elapsed()
                        .is_ok_and(|a| a < std::time::Duration::from_secs(600))
                });
            answers || recent
        };
        account_files::clean_up_old_logs(&state, env!("CARGO_PKG_VERSION"), &running);
    }
    let log = log_path();
    // Owner-only. Settings ▸ Privacy ▸ Extended diagnostics data: keep
    // earlier sessions' logs (Teams persists its logs past the in-memory
    // buffer); otherwise each start begins a fresh log. Either way it
    // rotates at the limit while OST runs.
    let file = log
        .parent()
        .and_then(|d| teams_cli::private_fs::create_private_dir(d).ok())
        .and_then(|_| {
            teams_cli::log_file::RotatingLog::open(
                log.clone(),
                previous_log_path(),
                EXTENDED_LOG_LIMIT,
                // (A start again after Qt's audio list stalled keeps the
                // first one's lines: TASK-1202.)
                backend::extended_diagnostics() || audio_start.attempt > 1,
            )
            .ok()
        });
    {
        use tracing_subscriber::prelude::*;
        let filter = || EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into());
        // Both logs take credentials out of every line before it's written
        // (teams_cli::redact): logs never hold a token. The file, kept on
        // disk, also loses what identifies people (names, addresses, phone
        // numbers, message text); so does stderr where it's kept
        // (stderr_level), while a terminal's copy keeps them.
        use teams_cli::redact::{Masked, Redacting};
        let stderr = tracing_subscriber::fmt::layer()
            .with_writer(Redacting(stderr_level(), std::io::stderr))
            .with_filter(filter());
        let to_file = file.map(|f| {
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(Masked(std::sync::Mutex::new(f)))
                .with_filter(EnvFilter::new("info"))
        });
        // The organization's policy may cap how much is logged
        // (maxLogLevel), on stderr and in the file alike.
        tracing_subscriber::registry()
            .with(teams_cli::policy::current().log_ceiling())
            .with(stderr)
            .with(to_file)
            .init();
    }
    for what in ignored_env {
        tracing::warn!("ignored {what} (test-harness builds only)");
    }
    tracing::info!(
        ms = web_gpu_took.as_millis() as u64,
        "web views' graphics: {web_gpu_line}"
    );
    // (What Qt WebEngine will read, for a run with a made-up driver.)
    #[cfg(feature = "test-harness")]
    if args.iter().any(|a| a.starts_with(web_gpu::TEST_FLAG)) {
        eprintln!(
            "web-gpu-test: QTWEBENGINE_CHROMIUM_FLAGS={:?}",
            std::env::var_os("QTWEBENGINE_CHROMIUM_FLAGS")
        );
    }
    teams_cli::policy::log_in_force();
    silent_bus::log(&session_bus);
    // The TLS library and the key exchange it offers (post-quantum hybrid
    // first or not), for diagnostics and audits (TASK-0520).
    tracing::info!(target: "ost_tls", "TLS: {}", teams_cli::tls::summary());
    backend::apply_policy_at_start();
    // The timelines kept on disk follow the kept chat list's rules: set
    // aside when the refresh token is refused, back for the same account
    // (TASK-0917).
    timeline_cache::follow_kept_aside();
    // What an ended sign-in set aside goes at its deadline: checked now,
    // with the timelines following, before the window. A start with no
    // account stays at the sign-in page and never reads the kept chat list,
    // whose reads check it too.
    teams_cli::auth::kept_aside::at_start();
    // Unsandboxed, OST names itself to xdg-desktop-portal before any portal
    // request (each waits for it): KDE's camera portal cancels an app it
    // can't name (TASK-0819).
    if !check_web {
        backend::runtime().spawn(teams_cli::calling::portal_bus::connection());
    }

    // Qt's and QML's messages lose credentials as OST's logs do.
    // SAFETY: no arguments; installs ost_qt_message (thread-safe, as Qt's
    // handler must be) once, before Qt starts.
    unsafe { ost_install_qt_message_handler() };
    // After a sign-out, this profile's web storage goes before Qt
    // WebEngine opens it again.
    backend::wipe_web_storage_if_signed_out();
    // Before the application: Teams' web apps (Whiteboard…) are embedded.
    // SAFETY: no arguments; on the main thread, once, before the
    // QGuiApplication exists, as the graphics API must be chosen.
    unsafe { ost_webengine_initialize() };
    // Before the application: OST's windows commit no alpha channel (only
    // its see-through overlays ask for one), so no compositor shows the
    // desktop through them (TASK-0860).
    // SAFETY: no arguments; on the main thread, once, before the
    // QGuiApplication exists, as Qt wants the default surface format set.
    unsafe { ost_opaque_surfaces() };
    let mut app = QGuiApplication::new();
    // A logout, systemctl stop or kill quits as Quit does: the teardown
    // below runs, so Qt WebEngine ends its zygote and renderers first
    // (TASK-0864).
    // SAFETY: on the main (GUI) thread, the application just made.
    if !app.is_null() && !unsafe { ost_quit_on_signals() } {
        tracing::warn!("quit on SIGTERM: no pipe; a signal ends OST without its teardown");
    }
    // --quit-signal-stuck-test: the main thread stuck outside the event
    // loop for good (as in Qt's PipeWire device list, TASK-1202), so a
    // SIGTERM can be checked to end OST anyway (tools/ci/quit-signal-guard-test.sh).
    #[cfg(feature = "test-harness")]
    if args.iter().any(|a| a == "--quit-signal-stuck-test") {
        eprintln!("quit-signal-stuck-test: the main thread is stuck from now on");
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }
    // After a restart: the earlier run's child processes, as they end.
    restart_fds::collect_old_children();
    // Qt Multimedia's audio devices, made now, before the backend and the
    // window's load, and timed: Qt's PipeWire backend can wait for good in
    // its first device list. Not back in 8 s: the first start starts OST
    // again (the same arguments: nothing has run yet); the second waits,
    // telling the desktop once (TASK-1202, audio_start.rs).
    if !app.is_null() {
        first_audio_devices(&audio_start, &start_args, &args, single);
    }
    // Wayland compositors match windows to io.github.RandyNorthrup.ost.desktop
    // by app id, which is how the window gets the OST icon.
    QGuiApplication::set_desktop_file_name(&QString::from("io.github.RandyNorthrup.ost"));
    // An OST without an installed desktop entry (a tarball, an AppImage, a
    // build folder) writes its own, or the taskbar shows no unread badge.
    // (Not for --check-web, which only checks Qt WebEngine.)
    if !check_web {
        launcher_badge::register_desktop_entry();
    }
    // The cache's pictures, previews and videos are trimmed to a size cap
    // now and then, least recently used first.
    teams_cli::api::disk_cache::spawn_sweeper();
    if let Some(mut app) = app.as_mut() {
        app.as_mut().set_application_name(&QString::from("OST"));
        app.as_mut()
            .set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    }
    // Web pages' "Segoe UI" is OST Sans where Segoe UI isn't installed,
    // before the first web view (TASK-0975).
    // Whatever goes wrong, OST starts as before, with one line in the log.
    // (A test-harness build's --no-web-segoe-alias leaves it off, for a
    // before and after; release builds refuse the flag.)
    #[cfg(target_os = "linux")]
    {
        #[cfg(feature = "test-harness")]
        let off = args.iter().any(|a| a == "--no-web-segoe-alias");
        #[cfg(not(feature = "test-harness"))]
        let off = false;
        if off {
            tracing::info!("web views' Segoe UI: left as it is (--no-web-segoe-alias)");
        } else {
            let started = std::time::Instant::now();
            // SAFETY: no arguments; on the main thread, the application
            // made (its resources and cache path), before any web view.
            let faces = unsafe { ost_webengine_fonts() };
            let ms = started.elapsed().as_millis() as u64;
            match faces {
                0 => tracing::info!(ms, "web views' Segoe UI: installed, used as it is"),
                n if n > 0 => tracing::info!(faces = n, ms, "web views' Segoe UI: OST Sans"),
                -1 => tracing::warn!(
                    "web views' Segoe UI: no fontconfig in the process; pages fall back as before"
                ),
                -2 => tracing::warn!(
                    "web views' Segoe UI: the cache folder can't be written; pages fall back as before"
                ),
                _ => tracing::warn!(
                    "web views' Segoe UI: fontconfig refused OST Sans; pages fall back as before"
                ),
            }
        }
    }
    // Teams' App language: its text, direction and culture, before any QML.
    backend::install_app_language();
    // The chat list's requests start now, while the window is made (not
    // for a room, or the video tiles' test, which signs nothing in).
    if !args.iter().any(|a| {
        a == "--room"
            || a.starts_with("--video-item-")
            || a.starts_with("--net-guard-test")
            || a.starts_with("--box-pictures-")
            || a == "--glue-test"
            || a == "--rtl-text-test"
            || a.starts_with("--a11y-press-test")
            || a == "--quit-signal-test"
            || a == CHECK_WEB_FLAG
    }) {
        backend::prefetch_overview();
    }
    // OST_QML_DEBUG=1 (development, test-harness builds only): QML
    // debugging services for qmlprofiler, before the engine is made.
    #[cfg(feature = "test-harness")]
    if std::env::var("OST_QML_DEBUG").is_ok_and(|v| v == "1") {
        // SAFETY: a plain Qt call with no arguments, before any engine.
        unsafe { ost_enable_qml_debugging() };
    }
    #[cfg(feature = "test-harness")]
    if let Some(servers) = sso_redirect_servers.take() {
        websso_redirect_test::serve(servers);
    }
    #[cfg(feature = "test-harness")]
    let video_test = video_item_test::start(&args);
    #[cfg(feature = "test-harness")]
    let guard_test = net_guard_test::start(&args);
    #[cfg(feature = "test-harness")]
    let box_pictures = box_pictures_test::start(&args);
    // --glue-test: the C++ glue QML calls, on their own (TASK-0591).
    #[cfg(feature = "test-harness")]
    let glue_test = args.iter().any(|a| a == "--glue-test");
    // --rtl-text-test: where texts and fields' hints stand in a
    // right-to-left window (src/i18n.cpp), without a language's catalogue
    // (TASK-1401).
    #[cfg(feature = "test-harness")]
    let rtl_text_test = args.iter().any(|a| a == "--rtl-text-test");
    // --a11y-press-test: a screen reader's press on hand-made buttons
    // (TASK-1225); `=off` runs it without src/a11ypress.cpp's factory, the
    // red drill, which must fail. Some(true): with the factory.
    #[cfg(feature = "test-harness")]
    let a11y_press_test = args
        .iter()
        .map(String::as_str)
        .find(|a| *a == "--a11y-press-test" || *a == "--a11y-press-test=off")
        .map(|a| a == "--a11y-press-test");
    // --quit-signal-test: --check-web's page, staying open, so a SIGTERM
    // can be checked to quit through the teardown below (TASK-0864).
    #[cfg(feature = "test-harness")]
    let quit_signal_test = args.iter().any(|a| a == "--quit-signal-test");
    // --style-my-room-preview: Teams' Style my room tile under its usual
    // gates, while OST's isn't built (TASK-0778; test-harness builds).
    #[cfg(feature = "test-harness")]
    video_effects::set_style_my_room_preview(
        args.iter()
            .any(|a| a == video_effects::STYLE_MY_ROOM_PREVIEW_FLAG),
    );
    // --style-my-room-test: two drawn pictures as if Style my room had
    // made them (no camera, nothing sent), for Apply and save and Remove.
    #[cfg(feature = "test-harness")]
    if args.iter().any(|a| a == "--style-my-room-test") {
        style_my_room::publish_harness_results();
    }
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // OST_QML_DIR (development, test-harness builds only): QML from a
        // checkout instead of the compiled-in copy.
        #[cfg(feature = "test-harness")]
        if let Some(dir) = std::env::var("OST_QML_DIR")
            .ok()
            .filter(|d| !d.is_empty())
            .and_then(|d| std::ffi::CString::new(d).ok())
        {
            // SAFETY: the engine is alive (borrowed here) on the GUI
            // thread, a QQmlApplicationEngine whose QQmlEngine base is at
            // its address (single inheritance); native.cpp installs a URL
            // interceptor it owns for the engine's life (leaked on purpose)
            // and copies `dir`, NUL-terminated and alive for the call.
            unsafe {
                ost_dev_qml_dir(
                    engine.as_mut().get_unchecked_mut() as *mut QQmlApplicationEngine
                        as *mut core::ffi::c_void,
                    dir.as_ptr(),
                )
            };
        }
        // The engine's network access refuses everything but local
        // resources, and rich text reads local pictures only from OST's
        // own folders (TASK-0583); before any QML loads.
        let roots = net_guard_roots();
        // SAFETY: the engine as above, on the GUI thread with the
        // application alive and before anything loads; netguard.cpp keeps
        // a static factory (never freed) and copies `roots`, NUL-terminated
        // and alive for the call.
        unsafe {
            ost_install_net_guard(
                engine.as_mut().get_unchecked_mut() as *mut QQmlApplicationEngine
                    as *mut core::ffi::c_void,
                roots.as_ptr(),
            )
        };
        // No file selector: OST has no "+selector" files, and its lookups
        // slowed every QML type load (TASK-0667). After the net guard, as
        // this loads one object to have the engine make its selector.
        // SAFETY: the engine as above, on the GUI thread before OST's QML
        // loads; native.cpp loads one QtObject (and deletes it) so the
        // engine makes its QQmlFileSelector, deletes that, and keeps no
        // pointer.
        unsafe {
            ost_drop_file_selector(
                engine.as_mut().get_unchecked_mut() as *mut QQmlApplicationEngine
                    as *mut core::ffi::c_void,
            )
        };
        // SAFETY: no arguments; on the GUI thread with the application
        // made, as native.cpp requires; it installs a static event filter.
        unsafe { ost_install_input_watch() };
        // SAFETY: the engine as above; it takes ownership of the provider
        // native.cpp makes, and keeps no other pointer.
        unsafe {
            ost_add_icon_provider(
                engine.as_mut().get_unchecked_mut() as *mut QQmlApplicationEngine
                    as *mut core::ffi::c_void,
            )
        };
        // SAFETY: as above, for pdfpages.cpp's provider.
        unsafe {
            ost_add_pdf_provider(
                engine.as_mut().get_unchecked_mut() as *mut QQmlApplicationEngine
                    as *mut core::ffi::c_void,
            )
        };
        // Harness runs: a crash leaves its stacks in the log (TASK-0518).
        // SAFETY: the engine as above, alive until the process ends (its
        // JavaScript engine pointer is only read by the crash handler).
        #[cfg(feature = "test-harness")]
        unsafe {
            ost_install_crash_trace(engine.as_mut().get_unchecked_mut()
                as *mut QQmlApplicationEngine
                as *mut core::ffi::c_void)
        };
        // A top-level QML file that doesn't load ends the run at once, after
        // Qt's own error text: a harness run at its start, not its time limit
        // (TASK-1136), and a damaged install's OST instead of running on with
        // no window (TASK-1137, handled where the event loop ends).
        // SAFETY: the engine as above; native.cpp connects lambdas to the
        // engine's signals, owned by a child of the engine.
        unsafe {
            ost_quit_on_load_failure(engine.as_mut().get_unchecked_mut()
                as *mut QQmlApplicationEngine
                as *mut core::ffi::c_void)
        };
        // A screen reader's press on every button (src/a11ypress.cpp,
        // TASK-1225): before the first QML file loads, as Qt looks up each
        // item's accessible interface when the item is made, and again
        // after it (below).
        #[cfg(feature = "test-harness")]
        if a11y_press_test.is_some() {
            unsafe extern "C" {
                /// Look up every object made, as a screen reader's bridge
                /// does (src/a11ypress.cpp, test-harness builds).
                fn ost_a11y_press_test_prepare();
            }
            // SAFETY: the GUI thread, before any QML; it keeps nothing.
            unsafe { ost_a11y_press_test_prepare() };
        }
        #[cfg(feature = "test-harness")]
        let a11y_press = a11y_press_test != Some(false);
        #[cfg(not(feature = "test-harness"))]
        let a11y_press = true;
        if a11y_press {
            // SAFETY: the GUI thread, before the event loop; it takes nothing.
            unsafe { ost_install_a11y_press() };
        }
        // --net-guard-test: rich text against the guards above;
        // --box-pictures-test: the message box's pictures through them;
        // --video-item-test / --video-item-bench: VideoFrame on its own;
        // --glue-test: the C++ glue's QML items; --rtl-text-test: texts in
        // a right-to-left window.
        #[cfg(feature = "test-harness")]
        if let Some(run) = &guard_test {
            engine.load_data(
                &cxx_qt_lib::QByteArray::from(run.qml.as_str()),
                &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/NetGuardTest.qml"),
            );
        } else if let Some(run) = &box_pictures {
            engine.load_data(
                &cxx_qt_lib::QByteArray::from(run.qml.as_str()),
                &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/BoxPicturesTest.qml"),
            );
        } else if video_test.is_some() {
            engine.load(&QUrl::from(
                "qrc:/qt/qml/com/ost/desktop/qml/VideoItemTest.qml",
            ));
        } else if glue_test {
            engine.load_data(
                &cxx_qt_lib::QByteArray::from(include_str!("glue_test.qml")),
                &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/GlueTest.qml"),
            );
        } else if rtl_text_test {
            unsafe extern "C" {
                /// The right-to-left layout alone (src/i18n.cpp,
                /// test-harness builds).
                fn ost_rtl_layout_for_test();
            }
            // SAFETY: the GUI thread, with the application made; it takes
            // nothing.
            unsafe { ost_rtl_layout_for_test() };
            engine.load_data(
                &cxx_qt_lib::QByteArray::from(include_str!("rtl_text_test.qml")),
                &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/RtlTextTest.qml"),
            );
        } else if a11y_press_test.is_some() {
            engine.load_data(
                &cxx_qt_lib::QByteArray::from(include_str!("a11y_press_test.qml")),
                &QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/A11yPressTest.qml"),
            );
            unsafe extern "C" {
                /// Run the cases once the window shows, then quit with
                /// their status (src/a11ypress.cpp, test-harness builds).
                fn ost_a11y_press_test_start();
            }
            // SAFETY: the GUI thread, the QML loaded; it keeps nothing.
            unsafe { ost_a11y_press_test_start() };
        } else if check_web || quit_signal_test {
            load_check_web(engine.as_mut());
        } else {
            engine.load(&QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/Main.qml"));
        }
        #[cfg(not(feature = "test-harness"))]
        if check_web {
            load_check_web(engine.as_mut());
        } else {
            engine.load(&QUrl::from("qrc:/qt/qml/com/ost/desktop/qml/Main.qml"));
        }
    }
    // The press factory again, newest: the first QML file installed Qt
    // Quick Templates' factory, which Qt would ask first (src/a11ypress.cpp).
    #[cfg(feature = "test-harness")]
    let a11y_press = a11y_press_test != Some(false);
    #[cfg(not(feature = "test-harness"))]
    let a11y_press = true;
    if a11y_press {
        // SAFETY: the GUI thread, before the event loop; it takes nothing.
        unsafe { ost_install_a11y_press() };
    }
    // (The harness tests' QML ends with its own status.)
    remove_other_qml_caches();
    let _qml_status = app.as_mut().map(|app| app.exec()).unwrap_or(0);
    // Every way out ends here (Quit, the tray's, the window closed, a
    // signal, Sign out, Refresh license, another account's restart): every
    // call of this process is ended before anything goes (TASK-1153).
    backend::end_every_call_at_exit();
    // --restart-test (with --quit-signal-test): this run's quit restarts OST
    // as Save and restart does, once: the new run comes without the flag
    // (tools/ci/audio-start-test.sh).
    #[cfg(feature = "test-harness")]
    let args: Vec<String> = {
        if args.iter().any(|a| a == RESTART_TEST_FLAG) {
            backend::request_restart_for_test();
        }
        args.iter()
            .filter(|a| *a != RESTART_TEST_FLAG)
            .cloned()
            .collect()
    };
    // Main.qml didn't load (a damaged install, TASK-1137): from here on
    // another launch starts by itself, as this one has no window to show. It
    // waits for this process's instance lock, so the rest of the way out
    // stays well under HANDOVER_WAIT.
    let load_failed = load_failure::happened();
    if load_failed && single {
        load_failure::give_up_instance_socket();
    }
    // --quit-signal-slow-test (with --quit-signal-test): a quit that takes
    // 12 s after the event loop took it (a hang-up, held cancels, drafts on
    // their way), which the stuck-quit guard must not cut off (TASK-1202).
    #[cfg(feature = "test-harness")]
    if args.iter().any(|a| a == "--quit-signal-slow-test") {
        eprintln!("quit-signal-slow-test: the quit takes 12 s");
        std::thread::sleep(std::time::Duration::from_secs(12));
    }
    // The run's exit status, whichever way it ends below. 7 where the
    // top-level QML file didn't load, in every build (TASK-1137): it wins, as
    // nothing of the run's own QML was there to end it with another. Else, in
    // a harness run, the one its QML ended it with: 7 where its own mode file
    // didn't load (TASK-1136; the log's "HARNESS-MODES FAILED" line, where
    // the first 7 has "didn't load; quitting"), 3 where the picture timer cut
    // a mode short (TASK-1046), 1 where --harness-modes-check or
    // --banner-screen-test found a fault.
    if load_failed {
        EXIT_OVERRIDE.store(load_failure::STATUS, std::sync::atomic::Ordering::SeqCst);
    }
    #[cfg(feature = "test-harness")]
    if !load_failed && _qml_status != 0 {
        EXIT_OVERRIDE.store(_qml_status, std::sync::atomic::Ordering::SeqCst);
    }
    // A harness run that changed the device's config fails (TASK-1047). Asked
    // at each end below once the engine and the application are gone: QML's
    // Settings write what they still hold as they go (TASK-1090). A run that
    // restarts keeps its folder, and what it found, for the next process.
    #[cfg(feature = "test-harness")]
    let mut config_isolation = config_isolation;
    #[cfg(feature = "test-harness")]
    let mut check_config = |restarting: bool| {
        if config_isolation
            .take()
            .is_some_and(|iso| iso.finish(restarting))
        {
            EXIT_OVERRIDE.store(
                harness_config::CHANGED_STATUS,
                std::sync::atomic::Ordering::SeqCst,
            );
        }
    };
    // The launcher's "Up next" meetings that are over by now come out
    // (TASK-0995).
    launcher_badge::up_next_at_quit();
    // A message still waiting to be scheduled is its chat's draft again
    // (TASK-1002).
    backend::drafts_at_quit();
    // A problem report still open was never sent: what it made goes.
    report_files::at_quit();
    // The desktop's notifications OST still shows go with it.
    notify_bus::close_all_at_quit();
    // The meetings' name masking still being written goes to disk before
    // the process ends or restarts (at most about 2 s; TASK-0901).
    if !backend::identity_mask::flush_kept(Some(std::time::Duration::from_secs(2))) {
        tracing::warn!("the meetings' name masking wasn't all kept in time");
    }
    // A sign-in renewal under way reaches its save too: a personal account's
    // refresh token is spent once Microsoft answered (TASK-1192).
    backend::runtime().block_on(teams_cli::auth::renewal_saved(
        std::time::Duration::from_secs(3),
    ));
    // --check-web: its page's verdict is the exit status.
    if check_web {
        drop(engine);
        drop(app);
        #[cfg(feature = "test-harness")]
        check_config(false);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        // SAFETY: as exit_without_static_teardown, with the check's status.
        unsafe { libc::_exit(exit_status(_qml_status)) };
    }
    #[cfg(feature = "test-harness")]
    if let Some(run) = guard_test {
        let status = net_guard_test::finish(run, _qml_status);
        drop(engine);
        drop(app);
        check_config(false);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        write_coverage_profile();
        // SAFETY: as exit_without_static_teardown, with the run's status.
        unsafe { libc::_exit(exit_status(status)) };
    }
    #[cfg(feature = "test-harness")]
    if let Some(run) = &box_pictures {
        let status = box_pictures_test::finish(run, _qml_status);
        drop(engine);
        drop(app);
        check_config(false);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        write_coverage_profile();
        // SAFETY: as exit_without_static_teardown, with the run's status.
        unsafe { libc::_exit(exit_status(status)) };
    }
    #[cfg(feature = "test-harness")]
    if glue_test || rtl_text_test || a11y_press_test.is_some() {
        drop(engine);
        drop(app);
        check_config(false);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        write_coverage_profile();
        // SAFETY: as exit_without_static_teardown, with the QML's status.
        unsafe { libc::_exit(exit_status(_qml_status)) };
    }
    #[cfg(feature = "test-harness")]
    if let Some(run) = video_test {
        let status = video_item_test::finish(run);
        drop(engine);
        drop(app);
        check_config(false);
        let _ = std::io::Write::flush(&mut std::io::stdout());
        write_coverage_profile();
        // SAFETY: as exit_without_static_teardown, with the run's status.
        unsafe { libc::_exit(exit_status(status)) };
    }
    // Main.qml didn't load: tell the user, now that the notifications of
    // before are closed. (Not in test runs, nor for --check-web, which has
    // ended above: whoever started them reads the log and the exit status.)
    if load_failed && !teams_cli::api::harness_guard::harness_run() {
        load_failure::tell(&log_path());
    }
    // Teams' Save and restart (and Sign out, which restarts to clear the
    // web storage): start again with the same arguments, straight away.
    // exec replaces the whole process, so nothing needs tearing down, and
    // tearing down a signed-in session's QML first can crash in libQt6Qml
    // before the restart happens (seen on sign-out, 2026-11-25).
    if backend::restart_requested()
        && let Ok(exe) = std::env::current_exe().map(|e| backend::installed_path(&e))
    {
        #[cfg(feature = "test-harness")]
        check_config(true);
        if single {
            release_instance_socket();
        }
        let err = restart_fds::exec(restart_command(exe, &args, link.as_deref(), qt_env::kept()));
        tracing::warn!("restart failed: {err}");
    }
    // Tear down our own Qt objects while the application still exists: the
    // QML engine (windows, Backend and its callbacks) first, then the app.
    // Web profiles and the application each deliver Chromium's queued
    // replies as they go, so the profiles go while QML can still take
    // them, and no web view outlives the engine (src/webengine.cpp,
    // TASK-0510).
    let (mut views, mut profiles) = (0, 0);
    if let Some(e) = engine.as_mut() {
        // SAFETY: on the GUI thread, after the event loop ended, with the
        // engine and the application alive; the engine's pointer and two
        // locals that outlive the call are passed.
        unsafe {
            ost_quit_web_begin(
                e.get_unchecked_mut() as *mut QQmlApplicationEngine as *mut core::ffi::c_void,
                &mut views,
                &mut profiles,
            )
        };
    }
    drop(engine);
    // SAFETY: on the GUI thread, the engine gone and the application still
    // alive.
    let left = unsafe { ost_quit_web_finish() };
    tracing::info!(views, profiles, left, "quit: web views and profiles closed");
    drop(app);
    // The first account signed out while others stay signed in: its web
    // storage goes now that Qt WebEngine has closed it (not at its next
    // start, which may be a long time away).
    backend::wipe_web_storage_if_signed_out();
    // An added account that signed out (or was refused) leaves nothing.
    backend::remove_profile_if_requested();
    // Quit: later launches start afresh.
    if single {
        release_instance_socket();
    }
    #[cfg(feature = "test-harness")]
    check_config(false);
    exit_without_static_teardown();
}

/// In a coverage build (the Coverage workflow's `--cfg ost_coverage`, with
/// `-C instrument-coverage`), write the run's coverage profile now: LLVM
/// writes it from an exit handler, which `_exit` skips, so an app that
/// quits through [`exit_without_static_teardown`] would leave none (the
/// integration flows, docs/testing/coverage.md). Nothing in any other build.
fn write_coverage_profile() {
    #[cfg(ost_coverage)]
    {
        unsafe extern "C" {
            fn __llvm_profile_write_file() -> i32;
        }
        // SAFETY: the profile runtime's own entry point, linked into every
        // instrumented binary; called once, as the process ends.
        unsafe {
            __llvm_profile_write_file();
        }
    }
}

/// Leave without running C++ static destructors. Qt Multimedia keeps its
/// PipeWire audio context in a global whose destructor (run from the exit
/// handlers) stops its PipeWire thread while that thread can still be
/// handling a registry event as other audio nodes go away (WebEngine's, our
/// sound effects'); it then copies into freed memory and the quit
/// segfaults (seen intermittently, backtrace: `__run_exit_handlers` →
/// `pw_thread_loop_stop` on the main thread, `memcpy` in libQt6Multimedia on
/// the "QAudioContext" thread). Our own objects are already gone, the log
/// file is written unbuffered, and the OS reclaims the rest, so nothing
/// needs those destructors; the Tokio workers and Chromium's threads stop
/// with the process instead of racing teardown too.
fn exit_without_static_teardown() -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    write_coverage_profile();
    unsafe extern "C" {
        fn _exit(status: i32) -> !;
    }
    // SAFETY: `_exit` only ends the process; it is called once, at the very
    // end of main, after every Rust value that needs dropping is dropped.
    unsafe { _exit(exit_status(0)) }
}

/// A status the run's end set instead of `status` (a harness run that
/// changed the device's config, TASK-1047; QML that didn't load,
/// [`load_failure::STATUS`]), else `status`.
static EXIT_OVERRIDE: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
fn exit_status(status: i32) -> i32 {
    match EXIT_OVERRIDE.load(std::sync::atomic::Ordering::SeqCst) {
        0 => status,
        o => o,
    }
}

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    use super::*;

    /// A harness run's --theme: Theme.qml's modes only (TASK-0675).
    #[test]
    fn a_harness_theme_is_one_of_theme_qmls_modes() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for ok in THEME_MODES {
            assert_eq!(
                harness_theme_error(&args(&["--x-test", &format!("--theme={ok}")])),
                None,
                "{ok}"
            );
        }
        assert_eq!(harness_theme_error(&args(&["--x-test"])), None);
        for bad in ["hc", "", "HighContrast", "Dark"] {
            let e = harness_theme_error(&args(&[&format!("--theme={bad}")]));
            assert_eq!(
                e.as_deref(),
                Some(format!("HARNESS: unknown --theme={bad} (one of light, dark, highContrast, classic, system)").as_str()),
                "{bad}"
            );
        }
    }

    /// The Style my room modes write the background setting: they run
    /// only in a profile of their own with a settings file of their own
    /// (TASK-0778).
    #[test]
    fn the_style_my_room_test_refuses_the_default_profile() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        for flag in ["--style-my-room-test", "--style-my-room-live"] {
            let e = style_my_room_test_error(&args(&[flag]), None, true);
            assert!(
                e.as_deref()
                    .is_some_and(|e| e.contains("OST_PROFILE") && e.contains(flag)),
                "{e:?}"
            );
            let e = style_my_room_test_error(&args(&[flag]), Some("meetx2"), false);
            assert!(
                e.as_deref()
                    .is_some_and(|e| e.contains("OST_HARNESS_SETTINGS")),
                "{e:?}"
            );
            assert_eq!(
                style_my_room_test_error(&args(&[flag]), Some("meetx2"), true),
                None
            );
        }
        assert_eq!(
            style_my_room_test_error(&args(&["--x-test"]), None, false),
            None
        );
    }

    /// Chromium's anti-throttling flags only with a video filter chosen.
    #[test]
    fn throttling_flags_only_with_a_filter() {
        let m = |v: serde_json::Value| v.as_object().unwrap().clone();
        assert!(!video_filter_in_use(&m(serde_json::json!({}))));
        assert!(!video_filter_in_use(&m(
            serde_json::json!({ "videoFilter": "" })
        )));
        assert!(!video_filter_in_use(&m(
            serde_json::json!({ "videoFilter": " " })
        )));
        assert!(video_filter_in_use(&m(
            serde_json::json!({ "videoFilter": "frame-1" })
        )));
    }

    /// The single-instance socket is its owner's alone, whatever mode the
    /// umask gave it.
    #[test]
    fn the_instance_socket_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("ost-sock-mode-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ost-desktop.sock");
        let _listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o777)).unwrap();
        owner_only_socket(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// One launch becomes the instance; the next hands its line over
    /// (also while the instance is still starting); a launch never removes
    /// the socket of an instance that holds the lock, and a socket left by
    /// a crash (no lock holder) is replaced.
    ///
    /// Checked in a process of its own. A process another test starts
    /// (the plan sandbox's, a helper's) holds a copy of every descriptor
    /// from its fork to its exec, so a listener or lock this test has just
    /// dropped can still be open there: a launch then reaches the
    /// "stopped" instance, or finds the "freed" lock busy (1 run in 10 of
    /// the whole binary at --test-threads=16 on a test PC).
    #[test]
    fn launches_hand_over_under_the_instance_lock() {
        use std::io::Read;
        use std::time::Duration;
        const ALONE: &str = "OST_INSTANCE_LOCK_TEST_ALONE";
        const NAME: &str = "tests::launches_hand_over_under_the_instance_lock";
        if std::env::var_os(ALONE).is_none() {
            let out = std::process::Command::new(std::env::current_exe().expect("the test binary"))
                .args(["--exact", NAME, "--test-threads=1"])
                .env(ALONE, "1")
                .output()
                .expect("the check's own process");
            let stdout = String::from_utf8_lossy(&out.stdout);
            assert!(
                out.status.success() && stdout.contains("1 passed"),
                "{stdout}{}",
                String::from_utf8_lossy(&out.stderr)
            );
            return;
        }
        let dir = std::env::temp_dir().join(format!("ost-sock-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("ost-desktop.sock");
        let Instance::Primary(listener, lock) = claim_instance(&path, "activate\n", Duration::ZERO)
        else {
            panic!("the first launch is the instance");
        };
        assert!(lock.is_some());
        let got = std::thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            let mut line = String::new();
            s.read_to_string(&mut line).unwrap();
            (line, listener)
        });
        assert!(matches!(
            claim_instance(&path, "link\tx\n", Duration::from_secs(5)),
            Instance::HandedOver
        ));
        let (line, listener) = got.join().unwrap();
        assert_eq!(line, "link\tx\n");
        // The instance stops answering but still holds the lock (starting
        // up, or hung): a launch waits, then runs alone, and leaves its
        // socket in place.
        drop(listener);
        assert!(matches!(
            claim_instance(&path, "activate\n", Duration::from_millis(300)),
            Instance::Alone
        ));
        assert!(path.exists());
        // The instance is gone (its lock with it): the stale socket is
        // replaced.
        drop(lock);
        assert!(matches!(
            claim_instance(&path, "activate\n", Duration::ZERO),
            Instance::Primary(_, Some(_))
        ));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    fn args(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn release_builds_take_only_ost_and_qt_options() {
        for ok in [
            &[][..],
            &["--room"],
            &["--help"],
            &["--print-policy"],
            &["--autostart"],
            &["--check-web"],
            &["-V"],
            &["-platform", "xcb"],
            &["-session", "1234_5678", "-reverse"],
            &["msteams:/l/meetup-join/19%3ameeting_abc%40thread.v2/0"],
            &["https://teams.microsoft.com/meet/2873487134553?p=abc"],
            &[
                "--room",
                "https://teams.microsoft.com/l/chat/19:a@thread.v2/conversations",
            ],
        ] {
            assert_eq!(release_argument_error(&args(ok)), None, "{ok:?}");
        }
        for (bad, why) in [
            (&["--nav-test"][..], "--nav-test"),
            (&["--cal-test", "--cal-page-steps=cv.x()"], "--cal-test"),
            (&["--loop-test"], "--loop-test"),
            (&["--quit-signal-test"], "--quit-signal-test"),
            (&["--quit-signal-stuck-test"], "--quit-signal-stuck-test"),
            (
                &["--audio-start-stall-test=1"],
                "--audio-start-stall-test=1",
            ),
            (&["--quit-signal-slow-test"], "--quit-signal-slow-test"),
            (&["--restart-test"], "--restart-test"),
            (&["--single-instance-test"], "--single-instance-test"),
            (
                &["--audio-start-await-lines=2"],
                "--audio-start-await-lines=2",
            ),
            (
                &["--audio-start-exec-hold-test=5"],
                "--audio-start-exec-hold-test=5",
            ),
            (&["/tmp/shot.png"], "/tmp/shot.png"),
            (&["--room", "--shots=/tmp"], "--shots=/tmp"),
            (&["--tray"], "--tray"),
            (&["-platform"], "-platform"),
            (&["--size=800x600"], "--size=800x600"),
            (&["https://example.com/"], "https://example.com/"),
            (
                &["msteams://evil.example/l/chat/19:a@thread.v2/x"],
                "msteams://evil.example/l/chat/19:a@thread.v2/x",
            ),
            (&["file:///etc/passwd"], "file:///etc/passwd"),
            // One link at a time.
            (
                &[
                    "msteams:/l/chat/19:a@thread.v2/x",
                    "msteams:/l/chat/19:b@thread.v2/x",
                ],
                "msteams:/l/chat/19:b@thread.v2/x",
            ),
        ] {
            assert_eq!(
                release_argument_error(&args(bad)).as_deref(),
                Some(why),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn release_builds_drop_the_debugging_port_and_chromium_switches() {
        let env = webengine_env(
            false,
            Some("9222"),
            " --remote-debugging-port=9333 --disable-gpu --remote-allow-origins=* \
              --disable-web-security --user-data-dir=/tmp/x --ignore-gpu-blocklist ",
        );
        assert_eq!(env.remote_debugging, None);
        assert_eq!(env.chromium_flags, "--disable-gpu --ignore-gpu-blocklist");
        assert_eq!(
            env.dropped,
            [
                "--remote-debugging-port=9333",
                "--remote-allow-origins=*",
                "--disable-web-security",
                "--user-data-dir=/tmp/x"
            ]
        );
        // A safe switch with a value isn't the switch itself.
        assert_eq!(
            webengine_env(false, None, "--disable-gpu=0 --remote-debugging-pipe").dropped,
            ["--disable-gpu=0", "--remote-debugging-pipe"]
        );
        assert_eq!(
            webengine_env(false, None, ""),
            WebEngineEnv {
                remote_debugging: None,
                chromium_flags: String::new(),
                dropped: vec![]
            }
        );
    }

    #[test]
    fn harness_builds_keep_the_debugging_port_and_chromium_switches() {
        let env = webengine_env(
            true,
            Some("9222"),
            "--remote-debugging-port=9333 --disable-gpu",
        );
        assert_eq!(env.remote_debugging.as_deref(), Some("9222"));
        assert_eq!(
            env.chromium_flags,
            "--remote-debugging-port=9333 --disable-gpu"
        );
        assert!(env.dropped.is_empty());
    }

    /// The restart's drain: a launch waiting in the listener's backlog is
    /// seen until it's accepted; the wait ends once quiet, or at its limit.
    #[test]
    fn the_restart_waits_for_launches_still_in_the_backlog() {
        use std::os::fd::AsRawFd;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::{Duration, Instant};
        let dir = std::env::temp_dir().join(format!("ost-drain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let fd = listener.as_raw_fd();
        assert!(!backlog_waiting(fd));
        let _client = std::os::unix::net::UnixStream::connect(&path).unwrap();
        assert!(backlog_waiting(fd));
        // Still waiting: the wait runs to its limit.
        let t = Instant::now();
        assert!(!wait_until_quiet(
            || backlog_waiting(fd),
            Duration::from_millis(300)
        ));
        assert!(t.elapsed() >= Duration::from_millis(300));
        let (_taken, _) = listener.accept().unwrap();
        assert!(!backlog_waiting(fd));
        assert!(wait_until_quiet(
            || backlog_waiting(fd),
            Duration::from_secs(5)
        ));
        // Busy a few rounds, then quiet: the wait ends soon after, not at its limit.
        let rounds = AtomicUsize::new(0);
        let t = Instant::now();
        assert!(wait_until_quiet(
            || rounds.fetch_add(1, Ordering::SeqCst) < 3,
            Duration::from_secs(5)
        ));
        assert!(t.elapsed() < Duration::from_secs(2));
        drop(listener);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A start that lost the instance to a launch waiting for the lock
    /// (TASK-1202): its own line first, then the lines the start before it
    /// had kept, in order, each on a connection of its own; with nobody
    /// listening, how many couldn't be sent (Codex on #1070).
    #[test]
    fn kept_launches_follow_the_own_one_to_the_running_ost() {
        use std::io::Read;
        let dir = std::env::temp_dir().join(format!("ost-pass-on-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("s");
        let listener = std::os::unix::net::UnixListener::bind(&path).unwrap();
        let own = "link\tmsteams:/l/chat/19:own@thread.v2/x\n";
        let kept = vec![
            "link\tmsteams:/l/chat/19:a@thread.v2/x\n".to_string(),
            "activate\n".to_string(),
        ];
        send_instance_line(&path, own).unwrap();
        assert_eq!(send_instance_lines(&path, &kept), 0);
        let got: Vec<String> = (0..3)
            .map(|_| {
                let (mut c, _) = listener.accept().unwrap();
                let mut line = String::new();
                c.read_to_string(&mut line).unwrap();
                line
            })
            .collect();
        assert_eq!(got, [own, kept[0].as_str(), kept[1].as_str()]);
        drop(listener);
        let _ = std::fs::remove_file(&path);
        assert_eq!(send_instance_lines(&path, &kept), 2);
        assert!(no_listener(&send_instance_line(&path, own).unwrap_err()));
        let _ = std::fs::remove_dir_all(&dir);
        // main passes them on right where its own launch was handed over.
        let src = include_str!("main.rs");
        let at = src
            .find("    if single && hand_over_to_running_instance(link.as_deref()) {\n")
            .unwrap();
        assert!(
            src[at..].lines().nth(1).unwrap().trim()
                == "pass_on_handed_over(&audio_start.handed_over);"
        );
    }

    #[test]
    fn a_link_launch_keeps_one_instance() {
        assert!(single_instance(&args(&[])));
        assert!(single_instance(&args(&[
            "msteams:/l/meetup-join/19%3ameeting_abc%40thread.v2/0"
        ])));
        assert!(!single_instance(&args(&["https://example.com/"])));
        // Auto-start's launch is a plain one (a test-harness build runs its
        // own instance for any argument).
        assert_eq!(
            single_instance(&args(&["--autostart"])),
            !cfg!(feature = "test-harness")
        );
        assert!(!single_instance(&args(&[
            "--nav-test",
            "msteams:/l/chat/19:a@thread.v2/x"
        ])));
        // A test run that listens as a plain start does (a test-harness
        // build only; a release refuses the option).
        assert_eq!(
            single_instance(&args(&["--quit-signal-test", "--single-instance-test"])),
            cfg!(feature = "test-harness")
        );
        assert_eq!(
            link_argument(&args(&["--room", "msteams:/l/chat/19:a@thread.v2/x"])),
            Some("msteams:/l/chat/19:a@thread.v2/x")
        );
        // Qt's own options don't make another instance (review M7), but in
        // a test-harness build they do.
        if cfg!(feature = "test-harness") {
            assert!(!single_instance(&args(&["-platform", "wayland"])));
            return;
        }
        assert!(single_instance(&args(&["-platform", "wayland"])));
        assert!(single_instance(&args(&[
            "-session",
            "abc",
            "-reverse",
            "msteams:/l/chat/19:a@thread.v2/x"
        ])));
        assert!(!single_instance(&args(&[
            "-platform",
            "wayland",
            "--nav-test"
        ])));
        assert!(!single_instance(&args(&[
            "-platform",
            "wayland",
            "https://example.com/"
        ])));
    }

    #[test]
    fn another_launchs_line_is_capped() {
        assert_eq!(
            read_instance_line(&b"activate\n"[..]).as_deref(),
            Some("activate\n")
        );
        assert_eq!(
            read_instance_line(&b"link\tmsteams:/l/chat/x\nmore"[..]).as_deref(),
            Some("link\tmsteams:/l/chat/x\n")
        );
        // Without its end, or longer than the cap: nothing.
        assert_eq!(read_instance_line(&b"activ"[..]), None);
        let long = format!("link\t{}\n", "a".repeat(INSTANCE_LINE_MAX as usize));
        assert_eq!(read_instance_line(long.as_bytes()), None);
        // A client that stalls: the socket's read timeout ends the read.
        let (a, b) = std::os::unix::net::UnixStream::pair().unwrap();
        b.set_read_timeout(Some(std::time::Duration::from_millis(50)))
            .unwrap();
        let started = std::time::Instant::now();
        assert_eq!(read_instance_line(b), None);
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        drop(a);
    }
}

#[cfg(test)]
#[path = "main_more_tests.rs"]
mod more_tests;

#[cfg(test)]
mod private_cache_tests;
