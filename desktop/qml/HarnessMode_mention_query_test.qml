// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --mention-query-test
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

    // --mention-query-test (TASK-0430). In OST Test Team's "OST test
    // channel" compose, types each of Teams' measured queries key by key
    // (as real key presses) and logs after each key whether the @ picker
    // is open and how many rows it has (QUERY lines), to set beside Teams
    // 26304's own steps on winpc. Sends nothing. --mention-query-in=<chat
    // id or name> uses that chat's compose instead, and
    // --mention-queries=<q>|<q>... other queries; --mention-query-rows logs
    // the rows themselves (TASK-0437).
    Timer {
        running: Qt.application.arguments.indexOf("--mention-query-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 1500; repeat: true
        property int step: 0
        property int qi: 0
        property int ci: 0
        readonly property string inChat: (Qt.application.arguments.find(a => a.startsWith("--mention-query-in=")) || "").slice(19)
        readonly property var asked: ((Qt.application.arguments.find(a => a.startsWith("--mention-queries=")) || "").slice(18)).split("|").filter(q => q)
        readonly property var queries: asked.length ? asked : ["@OST test channel 2 xy", "@zzzzzzzzzzzzzz", "@zz zz zz", "x (@OST a@O"]
        onTriggered: {
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const chats = chatBackend.chatsJson ? JSON.parse(chatBackend.chatsJson) : []
            const ch = inChat ? (chats.find(c => c.id === inChat || c.name === inChat) || (inChat.startsWith("19:") ? { id: inChat, name: "" } : null))
                : team ? team.channels.find(c => c.name === "OST test channel") : null
            // (A chat's name may not be listed yet: waited for a while.)
            if (!ch) { if (inChat && step++ < 20) return; console.warn("QUERY no chat"); Qt.quit(); return }
            if (step < 100) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name); step = 100; return }
            if (step === 100) { if (!inChat) conversation.posting = true; step++; return }
            const c = conversation.composeForTest()
            // The last key's result (the roster's answer has had time).
            if (ci > 0) {
                const rows = c.mentionRowsForTest()
                console.warn("QUERY", JSON.stringify(queries[qi][ci - 1]), rows.length ? "open " + rows.length : "closed", "|", JSON.stringify(c.plainText()), Qt.application.arguments.indexOf("--mention-query-rows") >= 0 ? JSON.stringify(rows) : "")
                if (ci >= queries[qi].length) { qi++; ci = 0 }
            }
            if (qi >= queries.length) { c.clearForTest(); if (!inChat) conversation.posting = false; console.warn("QUERY done"); Qt.quit(); return }
            if (ci === 0) { c.clearForTest(); c.focusEditor() }
            draftTyper.typeText(queries[qi][ci])
            ci++
        }
    }
    ]
}
