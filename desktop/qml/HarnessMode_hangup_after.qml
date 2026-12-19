// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --hangup-after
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

    // --hangup-after=<s>: with --call-test --remote-hangup, leave the call
    // <s> seconds after it (first) connects, whatever became of it (a
    // merge's group call, a transfer's new call); HANGUP lines.
    Timer {
        readonly property int secs: parseInt((Qt.application.arguments.find(a => a.startsWith("--hangup-after=")) || "=0").split("=")[1]) || 0
        running: Qt.application.arguments.some(a => a.startsWith("--hangup-after=")) && secs > 0 && callBackend.callState === "connected"
        interval: secs * 1000
        onTriggered: {
            console.warn("HANGUP after", secs, "s; peer", callBackend.callPeer, "thread", callBackend.callThreadId)
            needCallWindow().contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-before-hangup.png")); callBackend.hangUp(); quitTimer.start() })
        }
    },

    // --hangup-after=<s> (with a call test that stays, e.g. --remote-hangup
    // or --hold-test): leave the call <s> seconds after it connects, then
    // quit. CALL lines.
    Timer {
        readonly property int after: parseInt((Qt.application.arguments.find(a => a.startsWith("--hangup-after=")) || "--hangup-after=0").slice(15)) || 0
        running: Qt.application.arguments.some(a => a.startsWith("--hangup-after=")) && after > 0 && callBackend.callState === "connected"
        interval: after * 1000
        onTriggered: { console.warn("CALL leaving after", after, "s; sharing", callBackend.callSharing, "can share", callBackend.callCanShare); callBackend.hangUp(); quitTimer.start() }
    }
    ]
}
