// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-frames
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

    // --join-frames=burst: also the decoded video four times a second,
    // -burst-<epoch ms>-<key>.png (to see short animations).
    Timer {
        running: harness.admittedAt > 0 && callBackend.callState === "connected" && Qt.application.arguments.indexOf("--join-frames=burst") >= 0
        interval: 250; repeat: true
        onTriggered: {
            const v = JSON.parse(callBackend.callVideoJson || "{}")
            for (const k of Object.values(v)) backend.saveVideoFrame(k, window.shotPath.replace(".png", "-burst-" + Date.now() + "-" + k + ".png"))
        }
    }
    ]
}
