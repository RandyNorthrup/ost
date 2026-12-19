// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --realtime-test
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

    // --realtime-test=<chat id> with --shots=<dir> (TASK-0294): the chat
    // opened, then for --realtime-minutes (default 5) a REALTIME line
    // whenever what pushes change does: the newest messages and whether
    // your last one is Seen, the typing line, the chat list's unread
    // chats, Activity's count and newest item, the call state, and each
    // banner asked for (with a realtime-<n>.png on each change). Never
    // sends; quits at the end.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--realtime-test=")) && backend.signedIn && chatList.chats.length > 0
        interval: 1000; repeat: true
        property int ticks: 0
        property string last: ""
        property int shots: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const dir = (arg("--shots") || ".") + "/"
            const id = decodeURIComponent(arg("--realtime-test"))
            if (ticks++ === 0) { rail.current = "chat"; const e = chatList.chats.find(x => x.id === id); chatBackend.selectChat(id, e ? e.name : ""); return }
            const msgs = (chatBackend.messagesJson ? JSON.parse(chatBackend.messagesJson) : []).filter(m => m.kind === "message")
            const mine = msgs.filter(m => m.mine)
            const acts = chatBackend.activityJson ? JSON.parse(chatBackend.activityJson) : []
            const state = JSON.stringify({ chat: chatBackend.currentChatId, newest: msgs.slice(-2).map(m => (m.sender || "") + ": " + (m.text || "").slice(0, 50)),
                mineSeen: mine.length ? !!mine[mine.length - 1].seen : null, typing: chatBackend.typingText,
                unread: chatList.chats.filter(c => c.unread).map(c => c.name), activity: chatBackend.activityUnread,
                activityTop: acts.length ? acts[0].title + " | " + acts[0].preview + " | " + acts[0].context : "", call: callBackend.callState + " " + callBackend.callPeer })
            if (state !== last) { last = state; console.warn("REALTIME", new Date().toISOString().slice(11, 19), state); window.contentItem.grabToImage(r => r.saveToFile(dir + "realtime-" + (shots++) + ".png")) }
            if (ticks > 60 * (Number(arg("--realtime-minutes")) || 5)) Qt.quit()
        }
    },

    Connections {
        target: Qt.application.arguments.some(a => a.startsWith("--realtime-test=")) ? backend : null
        function onBannerRequested(json) { console.warn("REALTIME banner", new Date().toISOString().slice(11, 19), json) }
    }
    ]
}
