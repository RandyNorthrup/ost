// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --delete-test-messages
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

    // --delete-test-messages=<id,id…>: in the test group chat (or the channel
    // `--delete-in=<team>/<channel>`, `~` for spaces), delete those of your
    // own test messages (as Delete does), one every 3 s; then quit.
    Timer {
        readonly property var ids: { const a = Qt.application.arguments.find(a => a.startsWith("--delete-test-messages=")); return a ? a.slice(23).split(",").filter(x => x) : [] }
        readonly property var where: ((Qt.application.arguments.find(a => a.startsWith("--delete-in=")) || "").slice(12).replace(/~/g, " ")).split("/")
        readonly property var channel: {
            if (where.length !== 2) return null
            const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
            const t = teams.find(t => t.name === where[0])
            return t ? (t.channels.find(c => c.name === where[1]) || null) : null
        }
        // (`--delete-in=self`: your own chat.)
        readonly property var selfChat: where[0] === "self" ? (chatList.chats.find(c => c.name.indexOf("(You)") >= 0) || null) : null
        running: Qt.application.arguments.some(a => a.startsWith("--delete-test-messages=")) && ids.length > 0 && backend.signedIn && (where[0] === "self" ? !!selfChat : where.length === 2 ? !!channel : harness.testGroupChat() !== null)
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { const ch = selfChat || channel || harness.testGroupChat(); if (!ch) { harness.stopNoTestChat(); return } console.warn("DELETETEST in", ch.name, ch.id); chatBackend.selectChat(ch.id, ch.name) }
            else if (step - 2 < ids.length && step >= 2) { console.warn("DELETETEST", ids[step - 2]); chatBackend.deleteMessage(ids[step - 2]) }
            else if (step >= 2) { Qt.quit(); return }
            step++
        }
    }
    ]
}
