// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agent-store-test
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

    // --agent-store-test with --open-chat=<id> --shots=<dir>: the @ picker
    // (its Add agent row), then Teams' agent Store: overview, scrolled,
    // See all, a search for "poll"; logs what loaded, then quits.
    Timer {
        running: Qt.application.arguments.indexOf("--agent-store-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "agents-" + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).flatMap(t => t.channels).find(c => c.id === id)
                chatBackend.selectChat(id, ch ? ch.name : (chatList.chats.find(c => c.id === id) || { name: "OST agent test" }).name); return
            }
            const c = conversation.composeForTest()
            const s = agentStore.store
            if (step === 0) { if (conversation.isChannel) conversation.posting = true; c.focusEditor(); c.mentionForTest("@") }
            else if (step === 1) shot("picker")
            else if (step === 2) { c.clearForTest(); agentStore.show(id, conversation.isChannel) }
            else if (step > 2 && step < 13) {
                // Wait for the Store (up to ~25 s), then log and capture it.
                if ((!s || s.loading) && step < 12) { step++; return }
                console.warn("AGENTS loaded", JSON.stringify(s ? { installed: (s.installed || []).map(a => a.name), collections: (s.collections || []).map(x => x.title + " (" + x.apps.length + "): " + x.apps.slice(0, 3).map(a => a.name).join(", ")), error: s.error || "" } : null))
                shot("overview"); step = 14; return
            }
            else if (step === 14) agentStore.scrollForTest(600)
            else if (step === 15) shot("scrolled")
            else if (step === 16) { agentStore.seeAll = agentStore.collections[0] || null }
            else if (step === 17) shot("seeall")
            else if (step === 18) { agentStore.seeAll = null; agentStore.searchForTest("poll") }
            else if (step === 21) { const f = agentStore.found; console.warn("AGENTS search", JSON.stringify(f ? (f.results || []).map(a => a.name) : null)); shot("search") }
            else if (step === 22) { agentStore.close(); Qt.quit() }
            step++
        }
    }
    ]
}
