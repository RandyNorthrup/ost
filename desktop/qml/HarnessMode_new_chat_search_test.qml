// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --new-chat-search-test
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

    // --new-chat-search-test=<query> with --shots=<dir>: New chat, the
    // query typed in To: (Teams' typed suggestions: people and chats), the
    // suggestions logged (NEWCHATSEARCH) and newchat-search.png; with
    // --new-chat-search-pick the first chat suggestion is picked (Teams
    // opens it). Never sends.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--new-chat-search-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const q = decodeURIComponent(arg("--new-chat-search-test"))
            const dir = (arg("--shots") || ".") + "/"
            if (step === 1) { rail.current = "chat"; window.composing = true }
            else if (step === 2) needNewChat().setFieldForTest(q)
            else if (step === 5) { console.warn("NEWCHATSEARCH", q, needNewChat().suggestions.length, JSON.stringify(needNewChat().suggestions.map(x => (x.kind || (x.chat ? "chat" : "person")) + ":" + x.name + (x.sub ? " / " + x.sub : "")))); window.contentItem.grabToImage(r => r.saveToFile(dir + "newchat-search.png")) }
            else if (step === 6 && Qt.application.arguments.indexOf("--new-chat-search-pick") >= 0) { const c = needNewChat().suggestions.find(x => x.chat); if (c) needNewChat().pick(c) }
            else if (step === 8) { console.warn("NEWCHATSEARCH after", window.composing, chatBackend.currentChatId); Qt.quit() }
            step++
        }
    }
    ]
}
