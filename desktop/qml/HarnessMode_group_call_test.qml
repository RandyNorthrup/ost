// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --group-call-test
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

    // --group-call-test: call the the test group chat chat, stay 50 s,
    // capture the call window and People, hang up.
    Timer {
        running: Qt.application.arguments.indexOf("--group-call-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
            else if (step === 1) callBackend.startCall()
            else if (step === 20) {
                console.warn("GROUPCALL state", callBackend.callState, "meeting", callBackend.callMeeting, "roster", callBackend.callRosterJson)
                needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-group.png")))
                needCallWindow().side = "people"
            } else if (step === 21) needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-grouppeople.png")))
            else if (step === 22) callBackend.hangUp()
            else if (step === 24) Qt.quit()
            step++
        }
    }
    ]
}
