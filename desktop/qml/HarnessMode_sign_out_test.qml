// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --sign-out-test
//
// A test-harness mode (TASK-0866), moved out of HarnessTimers.qml. Only
// test-harness builds have it (desktop/build.rs). HarnessTimers.qml makes
// it when the run has one of the flags above ("always": in every harness
// run), in its own context: harness.<name>, HarnessTimers.qml's ids and
// Main.qml's (window, backend, ...) are in scope here as they were there.
// tools/harness/harness_modes.py check keeps that line in step with the
// blocks' own running conditions.

import QtQuick
// The names this file reads unqualified are HarnessTimers.qml's and
// Main.qml's (its context), which the linter can't see from here:
// qmllint disable unqualified
QtObject {
    property list<QtObject> timers: [

    // --sign-out-test: 15 s after signing in, Sign out as the profile
    // menu's does (TASK-0313: OST restarts with the same arguments and
    // clears this profile's web storage first; stop that run before
    // signing in again, or it signs out once more).
    Timer {
        running: Qt.application.arguments.indexOf("--sign-out-test") >= 0 && backend.signedIn
        interval: 15000
        onTriggered: { console.warn("SIGNOUT test: storage", backend.webStorageName(), "signing out"); backend.signOut() }
    }
    ]
}
