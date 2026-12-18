// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --zoom-test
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

    // --zoom-test: hold 150% for 12 s (for a screen capture), open the
    // menu at that zoom, then reset to 100% and quit.
    Timer {
        running: Qt.application.arguments.indexOf("--zoom-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            if (st === 0) window.setZoom(150)
            else if (st === 2) titleBar.moreMenuForTest(true)
            else if (st === 12) { console.warn("ZOOM", window.zoomPercent, window.contentItem.scale, window.contentItem.width, window.contentItem.height); titleBar.moreMenuForTest(false); window.zoomReset() }
            else if (st > 13) Qt.quit()
        }
    }
    ]
}
