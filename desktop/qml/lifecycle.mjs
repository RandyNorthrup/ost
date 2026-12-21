// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

// The main window's close and the tray (TASK-0839), as Teams 26334 does
// them (testpc1, 2026-12-19): its notification-area icon shows signed in
// or not (signed out: its logo with no badge, and Open Teams | Help › |
// Quit Teams), and closing the window leaves Teams running there, so Quit
// is always within reach. Used by Main.qml; tested by
// desktop/tests/lifecycle.test.mjs.

/// Whether OST shows its tray icon, signed in or not: a plain launch, one
/// with --tray, or the login autostart's.
export function trayShown(args, autostarted) {
    return args.length <= 1 || args.indexOf("--tray") >= 0 || (autostarted && args.length === 2);
}

/// What the tray shows: the presence's kind signed in, else "signedout"
/// (tray.rs: the plain logo, Open, Help › and Quit).
export function trayKind(signedIn, presenceKind) {
    return signedIn ? presenceKind : "signedout";
}

/// Whether closing the main window only hides it (OST keeps running in the
/// tray) rather than quitting: Settings' "On close, keep the application
/// running" on, a launch that keeps running (not one with arguments), and
/// a tray icon to come back and quit from. Without a tray (no
/// StatusNotifierItem host) closing quits, so OST never runs on with no
/// window and no way to quit.
export function closeHides(keepRunning, reallyQuit, trayShownNow, trayMissing) {
    return keepRunning !== "false" && !reallyQuit && trayShownNow && !trayMissing;
}
