// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --replies-lines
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

    // --replies-lines with --open-chat=<channel id> (TASK-0388): the
    // channel's posts, older ones loaded too, each with its replies line as
    // shown (REPLIESLINES lines: post id, text, replies, the line or ""),
    // then quits.
    Timer {
        running: Qt.application.arguments.indexOf("--replies-lines") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 3000; repeat: true
        property int tick: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            if (tick === 0) {
                const ch = JSON.parse(chatBackend.teamsJson).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                if (!ch) return
                rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name)
            } else if (tick < 3 || (chatBackend.messagesHasOlder && tick < 40)) {
                if (tick >= 3 && !chatBackend.messagesLoadingOlder) chatBackend.loadOlderMessages()
            } else {
                const cp = conversation.channelPostsForTest()
                for (const g of cp.posts || []) {
                    const p = g.post || {}
                    const text = String(p.subject || p.text || p.kind || "").replace(/\s+/g, " ").slice(0, 40)
                    console.warn("REPLIESLINES", g.id, JSON.stringify(text), "replies", g.replies.length, JSON.stringify(g.replies.length > 3 ? cp.repliesSummary(g.replies) : ""))
                }
                stop(); Qt.quit(); return
            }
            tick++
        }
    }
    ]
}
