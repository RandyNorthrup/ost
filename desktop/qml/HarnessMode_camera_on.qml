// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --call-out --call-panes --call-person --call-test --hold-test --transfer-test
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

    Connections {
        target: callBackend
        enabled: harness.callTest
        function onCallStateChanged() {
            console.warn("CALL-STATE", callBackend.callState)
            if (callBackend.callState === "ringing") {
                callTestTimer.step = "ring"; callTestTimer.restart()
            } else if (callBackend.callState === "connected") {
                // --camera-on: turn the camera on once connected.
                if (Qt.application.arguments.indexOf("--camera-on") >= 0 && callBackend.callCanVideo && !callBackend.callCameraOn) callBackend.toggleCamera()
                callTestTimer.step = "talk"; callTestTimer.interval = Qt.application.arguments.indexOf("--camera-on") >= 0 ? 15000 : 8000; callTestTimer.restart()
            } else if (callBackend.callState === "ended" && (harness.remoteHangup || harness.callOut)) {
                quitTimer.start()
            }
        }
    }
    ]
}
