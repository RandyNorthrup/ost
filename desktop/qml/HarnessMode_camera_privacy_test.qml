// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --camera-privacy-test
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

    // --camera-privacy-test (TASK-0321/0322/0308): which camera opens, and
    // when. Idle for 8 s; the video clip recorder in camera mode (silent,
    // nothing recorded) for 6 s, then closed; idle 6 s; Settings ▸
    // Recognition's face capture (not started; one photo saved to its
    // capture folder) for 6 s, then closed; idle 6 s, quit. CAMPRIV lines log each step with the time, to match the
    // camera's open handles sampled from outside.
    Timer {
        running: Qt.application.arguments.indexOf("--camera-privacy-test") >= 0 && backend.signedIn
        interval: 1000; repeat: true
        property int step: 0
        property var rec: null
        property var face: null
        onTriggered: {
            const log = (...a) => console.warn("CAMPRIV", "t=" + step, new Date().toISOString().slice(11, 23), ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const t = step++
            if (t === 0) log("idle")
            else if (t === 8) { rec = conversation.clipRecorderForTest(); rec.testSilent = true; rec.openFor(chatBackend.currentChatId); log("recorder open") }
            else if (t === 13) log("recorder", rec.stateForTest())
            else if (t === 14) { rec.reset(); rec.close(); log("recorder closed") }
            // --camera-portal-only (TASK-0819): just the recorder's camera
            // (through the Camera portal with OST_CAMERA_PORTAL=1): no face
            // capture, no photo, no picture taken.
            else if (t === 16 && Qt.application.arguments.indexOf("--camera-portal-only") >= 0) { log("done"); Qt.quit() }
            else if (t === 20) { rail.current = "settings"; needSettings().pageForTest("recognition") }
            else if (t === 22) { face = needSettings().faceDialogForTest(); face.show(); log("face open") }
            else if (t === 27) log("face", face.cameraForTest(backend.capturePath("camera-privacy-test.jpg")))
            else if (t === 28) { face.close(); log("face closed") }
            else if (t === 34) { log("done"); Qt.quit() }
        }
    }
    ]
}
