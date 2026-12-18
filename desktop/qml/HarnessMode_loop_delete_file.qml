// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --loop-delete-file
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

    // --loop-delete-file=<drive id>|<item id>: delete a test Loop page's
    // file (to its site's recycle bin), log LOOPTEST deleted, quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--loop-delete-file=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const v = (Qt.application.arguments.find(a => a.startsWith("--loop-delete-file=")) || "").slice("--loop-delete-file=".length).split("|")
            if (step === 0 && v.length === 2) filesBackend.driveDelete(v[0], v[1])
            else if (step === 3) { console.warn("LOOPTEST deleted", v[1] || ""); Qt.quit() }
            step++
        }
    }
    ]
}
