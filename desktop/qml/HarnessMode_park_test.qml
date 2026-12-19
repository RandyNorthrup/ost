// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: always
// always: it logs PARK code whenever a call is parked, in any harness run
//   (live call checks read it); only --park-test adds the picture.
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

    // --park-test: with --call-test --remote-hangup (or --call-out), 8 s
    // after a 1:1 call connects, More ▸ Park Call; PARK lines (the bar's
    // Park Call, the pickup code), `-park-more.png`.
    Timer {
        running: Qt.application.arguments.indexOf("--park-test") >= 0 && callBackend.callState === "connected"
        interval: 8000
        onTriggered: {
            console.warn("PARK can park", callBackend.callCanPark, "bar", JSON.stringify(needCallWindow().ubar.more.map(s => s.items.map(i => i.name))))
            needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-park-more.png")))
            callBackend.parkCall()
        }
    },

    // A parked call's pickup code (the backend's toast says Teams'
    // "Share this code … to retrieve the call").
    Connections {
        target: callBackend
        function onCallParkCodeChanged() {
            if (!callBackend.callParkCode) return
            console.warn("PARK code", callBackend.callParkCode)
            if (Qt.application.arguments.indexOf("--park-test") >= 0) parkedShot.start()
        }
    }
    ]
}
