// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meet-now-test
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

    // --meet-now-test: Meet now in the test group chat (with --meet-join, join
    // its ongoing call instead), stay 50 s (capturing the header before and
    // in the call, and the call window), log the call state, hang up.
    Timer {
        // (--meet-now-chat=<name>, "~" for spaces: that chat instead of the
        // test group chat. Only a chat of OST test accounts
        // (harness.testOnlyChat): any other is refused with a HARNESS line
        // and nothing is started.)
        readonly property bool wanted: Qt.application.arguments.indexOf("--meet-now-test") >= 0
        readonly property string chatName: (Qt.application.arguments.find(a => a.startsWith("--meet-now-chat=")) || "").slice(16).replace(/~/g, " ")
        readonly property var chosen: {
            if (!wanted || !backend.signedIn) return null
            if (!chatName) return harness.testGroupChat()
            const c = chatList.chats.find(x => x.name === chatName) || null
            if (c && !harness.testOnlyChat(c)) { harness.refuse("--meet-now-chat " + chatName + ": not all its members are OST test accounts"); return null }
            return c
        }
        running: wanted && chosen !== null
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { const c = chosen; if (!c || !harness.testOnlyChat(c)) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
            else if (step === 1) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-header.png")))
            else if (step === 2) { if (Qt.application.arguments.indexOf("--meet-join") >= 0) callBackend.joinGroupCall(); else callBackend.meetNow() }
            else if (step === 6) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-incall.png")))
            else if (step === 8) { console.warn("MEETNOW state", callBackend.callState, "meeting", callBackend.callMeeting, "thread", callBackend.callThreadId, "roster", callBackend.callRosterJson); needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-meetnow.png"))) }
            else if (step === 7 && Qt.application.arguments.indexOf("--meet-unmute") >= 0 && callBackend.callMuted) callBackend.toggleMute()
            else if (step >= 9 && step <= 21) console.warn("MEETNOW media muted", callBackend.callMuted, "camera", callBackend.callCameraOn, "sharing", callBackend.callSharing)
            else if (step === 22) callBackend.hangUp()
            else if (step === 26) { console.warn("MEETNOW after", callBackend.callState); Qt.quit() }
            step++
        }
    }
    ]
}
