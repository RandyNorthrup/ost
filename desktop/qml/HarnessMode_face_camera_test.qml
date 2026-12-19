// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --face-camera-test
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

    // --face-camera-test: Settings ▸ Recognition's face capture dialog
    // opened (nothing captured or sent): FACECAM lines with its camera list,
    // the camera it opened and whether it runs, then closed (FACECAM closed:
    // the camera let go); quits. No pictures.
    Timer {
        running: Qt.application.arguments.indexOf("--face-camera-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const face = needSettings().faceDialogForTest()
            const st = step++
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("recognition") }
            else if (st === 1) face.show()
            else if (st >= 3 && st <= 6) console.warn("FACECAM", JSON.stringify(face.cameraForTest("")))
            else if (st === 7) face.close()
            else if (st === 9) console.warn("FACECAM closed", JSON.stringify(face.cameraForTest("")))
            else if (st === 10) Qt.quit()
        }
    }
    ]
}
