// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --unpark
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

    // --unpark=<code>: once signed in, retrieve the parked call with that
    // pickup code (a call to the park server); 25 s in, `-unparked.png` and
    // hang up. UNPARK lines.
    Timer {
        readonly property string code: (Qt.application.arguments.find(a => a.startsWith("--unpark=")) || "").split("=")[1] || ""
        running: code.length > 0 && backend.signedIn
        interval: 6000
        onTriggered: { console.warn("UNPARK", code); callBackend.unparkCall(code) }
    },

    Connections {
        target: callBackend
        enabled: Qt.application.arguments.some(a => a.startsWith("--unpark="))
        function onCallStateChanged() {
            console.warn("UNPARK state", callBackend.callState, callBackend.callPeer, backend.statusText)
            if (callBackend.callState === "connected") unparkHang.start()
            if (callBackend.callState === "ended") quitTimer.start()
        }
    }
    ]
}
