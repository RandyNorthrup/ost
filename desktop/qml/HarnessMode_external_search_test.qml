// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --external-search-test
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

    // --external-search-test=<address> with --shots=<dir>: the new chat
    // form finds someone on Teams free by their address (EXTSEARCH lines,
    // external-search.png); with --external-search-send=<text> the first
    // external person is picked and <text> sent (the chat is made with it;
    // external-search-sent.png). Then quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--external-search-test=")) && backend.signedIn && chatList.chats.length > 1
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const log = (...a) => console.warn("EXTSEARCH", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const dir = (arg("--shots") || ".") + "/"
            const q = decodeURIComponent(arg("--external-search-test"))
            const text = decodeURIComponent(arg("--external-search-send"))
            if (step === 0) { rail.current = "chat"; window.composing = true }
            else if (step === 1) needNewChat().setFieldForTest(q)
            else if (step === 5) { log("suggestions", needNewChat().suggestions.map(x => ({ id: x.id, name: x.name, sub: x.sub, external: !!x.external }))); window.contentItem.grabToImage(r => r.saveToFile(dir + "external-search.png")) }
            else if (step === 6 && text) { const p = needNewChat().suggestions.find(x => x.external); log("pick", p || null); if (p) { needNewChat().pick(p); needNewChat().setMessage(text) } }
            else if (step === 7 && text) { needNewChat().submit() }
            else if (step === 12 && text) { log("after send", chatBackend.currentChatId, conversation.chatName, conversation.externalOneOnOne, conversation.messages.filter(m => m.kind === "message").slice(-2).map(m => (m.sender || "") + ": " + (m.text || ""))); window.contentItem.grabToImage(r => r.saveToFile(dir + "external-search-sent.png")) }
            else if (step === 13) Qt.quit()
            step++
        }
    }
    ]
}
