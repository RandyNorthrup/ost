// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --unpark-dialog-test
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

    // --unpark-dialog-test: open the Calls app and its "Pick up a parked
    // call" dialog, capture it (`-unpark-dialog.png`), and quit.
    Timer {
        running: Qt.application.arguments.indexOf("--unpark-dialog-test") >= 0 && backend.signedIn
        interval: 3500; repeat: false
        onTriggered: {
            rail.current = "calls"
            needCalls().openUnparkForTest()
            captureTimer.start()
        }
    }
    ]
}
