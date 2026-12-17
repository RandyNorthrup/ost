// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --leave-confirm-test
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

    // --leave-confirm-test: Settings ▸ General's Meeting and Time zone
    // cards, then "Ask me to confirm when I leave a meeting" on in a Meet
    // now in the test group chat: Leave asks (captured), then the call is
    // left; the setting is put back. Logs LEAVE lines.
    Timer {
        running: Qt.application.arguments.indexOf("--leave-confirm-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        property string before: ""
        onTriggered: {
            const log = (...a) => console.warn("LEAVE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0: before = settingsBackend.setting("leaveConfirmation"); settingsBackend.setSetting("leaveConfirmation", "true"); rail.current = "settings"; needSettings().pageForTest("general"); break
            case 1: needSettings().scrollForTest(); break
            case 2: window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-general.png"))); break
            case 3: { rail.current = "chat"; const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name); break }
            case 4: callBackend.meetNow(); break
            case 9: log("call", callBackend.callState, "meeting", needCallWindow().meeting); needCallWindow().leaveAsked(); break
            case 10: needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-ask.png"))); log("still in call", callBackend.callState); break
            case 11: needCallWindow().leave(); break
            case 13: log("after", callBackend.callState); settingsBackend.setSetting("leaveConfirmation", before); break
            case 14: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
