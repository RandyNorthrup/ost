// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --meeting-tab-test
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

    // --meeting-tab-test=<tab name> with --open-chat=<meeting chat id>
    // --shots=<dir>: a meeting chat's tabs and "+N" (logged, captured),
    // then that tab opened (Breakout Rooms, Q&A, Meeting Whiteboard),
    // captured after 10 and 25 s (meeting-tab-*.png); quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--meeting-tab-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--open-chat"), which = arg("--meeting-tab-test").replace(/_/g, " ").replace("QnA", "Q&A")
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "meeting-tab-" + n + ".png"))
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, (chatList.chats.find(c => c.id === id) || { name: "OST meeting tab test" }).name); return }
            if (step === 1) { console.warn("MEETINGTAB tabs", JSON.stringify(conversation.tabNames), "meeting", chatBackend.chatMeetingJson); shot("header") }
            else if (step === 2) conversation.overflowMenuForTest()
            else if (step === 3) shot("overflow")
            else if (step === 4) { conversation.closeOverflowForTest(); conversation.tab = which }
            else if (step === 8) { const h = conversation.meetingAppTabForTest(); console.warn("MEETINGTAB breakout", callBackend.meetingBreakoutJson, "host", h ? h.hostStateForTest() : ""); shot("open-10s") }
            else if (step === 14) { const h = conversation.meetingAppTabForTest(); console.warn("MEETINGTAB host", h ? h.hostStateForTest() : ""); shot("open-25s") }
            else if (step === 15) { if (Qt.application.arguments.indexOf("--meeting-tab-stay") < 0) Qt.quit(); return }
            step++
        }
    }
    ]
}
