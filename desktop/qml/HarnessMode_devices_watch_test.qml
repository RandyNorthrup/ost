// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --devices-watch-test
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

    // --devices-watch-test[=<seconds>] (default 60): Settings ▸ Devices
    // left open, no pictures; every 2 s a DEVWATCH line with its camera
    // list, the chosen camera, whether the preview runs and the preview's
    // newest frame (sequence, size, a checksum: no picture). For cameras
    // coming and going while the page shows. Then quits.
    Timer {
        readonly property int secs: parseInt((Qt.application.arguments.find(a => a.startsWith("--devices-watch-test")) || "").split("=")[1] || "60") || 60
        running: Qt.application.arguments.some(a => a.startsWith("--devices-watch-test")) && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("devices") }
            else console.warn("DEVWATCH", "t=" + step * 2, new Date().toISOString().slice(11, 23), JSON.stringify(needSettings().cameraForTest()), "self", backend.videoFrameStats("self") || "none")
            if (++step * 2 > secs) Qt.quit()
        }
    }
    ]
}
