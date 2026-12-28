// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

//! The bundled Qt keeps the system's Qt out (0.6.1).
//!
//! The AppImage, the tarball (which carries the AppImage) and AUR `ost-bin`
//! (the AppImage's files, run directly) bundle their own Qt. A variable that
//! points Qt at the system's Qt (`QT_PLUGIN_PATH=/usr/lib/.../qt6/plugins`,
//! set by some desktops, distributions and users) made that Qt load the
//! system's plugins, built for another Qt version, and OST crashed at start.
//! So in those builds (`cfg(ost_bundled_qt)`: build-appimage.sh's build,
//! OST_BUNDLED_QT=1) `main` takes these variables out of OST's own
//! environment before anything starts, and puts the user's values back on
//! every program OST starts ([`restore_for_child`], [`kept_envs`]): a
//! browser, a file manager, system settings, the desktop's own helpers and
//! OST itself when it restarts (whose shield then keeps them again) get the
//! environment they would have had. The one exception is the Copilot
//! sandbox (ka_sandbox.rs), which starts with an empty environment on
//! purpose. Links reach no program through Qt: QDesktopServices hands them
//! to the Backend (native.cpp), which starts xdg-open with [`restore_for_child`].
//! Every other package (.deb, .rpm, AUR `ost`, the Flatpak) uses the
//! system's or its runtime's Qt and keeps them all.
//!
//! In every build, the flags OST gives its own Qt WebEngine
//! (QTWEBENGINE_CHROMIUM_FLAGS, [`set_web_flags`]) stay OST's: the programs
//! it starts, and OST itself when it restarts, get the person's value, or
//! none, so a flag of OST's never comes back as if the person had set it
//! (TASK-0970).

use std::ffi::OsString;
use std::sync::OnceLock;

/// What can make a Qt load another Qt's plugins, QML modules or Qt WebEngine
/// helper and resources. (LD_LIBRARY_PATH stays: the bundle's libraries are
/// found by RUNPATH first.)
pub const SYSTEM_QT_VARS: [&str; 7] = [
    "QT_PLUGIN_PATH",
    "QT_QPA_PLATFORM_PLUGIN_PATH",
    "QML_IMPORT_PATH",
    "QML2_IMPORT_PATH",
    "QTWEBENGINEPROCESS_PATH",
    "QTWEBENGINE_RESOURCES_PATH",
    "QTWEBENGINE_LOCALES_PATH",
];

/// The user's values of [`SYSTEM_QT_VARS`] that [`shield`] took out.
static KEPT: OnceLock<Vec<(&'static str, OsString)>> = OnceLock::new();

/// In a build with the bundled Qt, takes [`SYSTEM_QT_VARS`] out of this
/// process's environment and keeps their values for its children; in any
/// other build, nothing. Call it first thing in `main`, before any thread.
pub fn shield() {
    if !cfg!(ost_bundled_qt) {
        return;
    }
    let kept = take(
        |k| std::env::var_os(k),
        // SAFETY: called first thing in `main`, before any thread exists, so
        // nothing else reads or writes the environment meanwhile.
        |k| unsafe { std::env::remove_var(k) },
    );
    let _ = KEPT.set(kept);
}

/// The set ones of [`SYSTEM_QT_VARS`] (by `get`), each removed (by `remove`)
/// and returned with its value.
pub fn take(
    get: impl Fn(&str) -> Option<OsString>,
    mut remove: impl FnMut(&str),
) -> Vec<(&'static str, OsString)> {
    let mut kept = Vec::new();
    for name in SYSTEM_QT_VARS {
        if let Some(value) = get(name) {
            remove(name);
            kept.push((name, value));
        }
    }
    kept
}

/// Qt WebEngine's flags for Chromium.
const WEB_FLAGS: &str = "QTWEBENGINE_CHROMIUM_FLAGS";

/// The person's value of [`WEB_FLAGS`] (None: not set), once OST changed it.
static PERSONS_WEB_FLAGS: OnceLock<Option<OsString>> = OnceLock::new();

/// Sets the flags OST's own Qt WebEngine reads (none: takes the variable
/// out). The person's value is kept for the programs OST starts. Call it in
/// `main` only, before any other thread.
pub fn set_web_flags(flags: &str) {
    PERSONS_WEB_FLAGS.get_or_init(|| std::env::var_os(WEB_FLAGS));
    // SAFETY: called in `main` while it is the only thread, so nothing else
    // reads or writes the environment meanwhile.
    unsafe {
        if flags.is_empty() {
            std::env::remove_var(WEB_FLAGS);
        } else {
            std::env::set_var(WEB_FLAGS, flags);
        }
    }
}

/// [`WEB_FLAGS`] as the person set it, whatever OST made of it since.
pub fn persons_web_flags() -> Option<OsString> {
    match PERSONS_WEB_FLAGS.get() {
        Some(theirs) => theirs.clone(),
        None => std::env::var_os(WEB_FLAGS),
    }
}

/// `cmd` with the person's flags in place of OST's: `theirs` is None when
/// OST changed nothing, Some(None) when the person had set none.
pub fn restore_web_flags(cmd: &mut std::process::Command, theirs: Option<&Option<OsString>>) {
    match theirs {
        Some(Some(value)) => cmd.env(WEB_FLAGS, value),
        Some(None) => cmd.env_remove(WEB_FLAGS),
        None => cmd,
    };
}

/// Gives a program OST starts the user's values that [`shield`] took out of
/// OST's own environment, and the person's web flags.
pub fn restore_for_child(cmd: &mut std::process::Command) {
    restore(cmd, kept());
}

/// The values [`shield`] took out (none in other builds).
pub fn kept() -> &'static [(&'static str, OsString)] {
    KEPT.get().map_or(&[], Vec::as_slice)
}

/// [`kept`] as `Command::envs` takes them, for a command that isn't a
/// `std::process::Command` (tokio's) or is built in one expression. (`envs`
/// can't take a variable out: where the person had set no web flags, their
/// variable is empty, which Qt WebEngine reads as none.)
pub fn kept_envs() -> impl Iterator<Item = (&'static str, &'static OsString)> {
    static NONE: OsString = OsString::new();
    let web = PERSONS_WEB_FLAGS
        .get()
        .map(|theirs| (WEB_FLAGS, theirs.as_ref().unwrap_or(&NONE)));
    kept().iter().map(|(name, value)| (*name, value)).chain(web)
}

/// `kept`'s values, set on `cmd`, and the person's web flags.
pub fn restore(cmd: &mut std::process::Command, kept: &[(&'static str, OsString)]) {
    for (name, value) in kept {
        cmd.env(name, value);
    }
    restore_web_flags(cmd, PERSONS_WEB_FLAGS.get());
}
