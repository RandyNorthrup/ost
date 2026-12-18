// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --stamp-test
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

    // --stamp-test [--open-chat=<id>] (TASK-0451): opens each listed chat
    // (or only that one) and logs the messages and call rows sent 6 to 8
    // calendar days ago (STAMP lines: chat, id, kind, local time, whole
    // days, the header or row time and the day divider's label), then with
    // --open-chat brings the first such message into view and saves the
    // shot (--shot=). Reads only.
    Timer {
        running: Qt.application.arguments.indexOf("--stamp-test") >= 0 && chatList.chats.length > 1
        interval: 3000; repeat: true
        property int step: 0
        property var queue: null
        property string firstId: ""
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            if (!queue) queue = want ? chatList.chats.filter(c => c.id === want) : chatList.chats.slice(0, 40)
            const now = new Date()
            if (step >= 1000) {
                if (step === 1002) window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath); console.warn("STAMP shot", window.shotPath) })
                else if (step === 1003) { console.warn("STAMP done"); Qt.quit() }
            } else if (step % 2 === 0) {
                const c = queue[step / 2]
                if (!c) {
                    if (want && firstId) { conversation.jumpToMessage(firstId); step = 1000; return }
                    console.warn("STAMP done"); Qt.quit(); return
                }
                chatBackend.selectChat(c.id, c.name)
            } else {
                const c = queue[(step - 1) / 2]
                const ms = (conversation.messages || []).filter(m => m.time && !m.deleted)
                for (const m of ms) {
                    const d = new Date(m.time), cal = conversation.daysAgo(d)
                    if (cal < 6 || cal > 8) continue
                    if (!firstId && cal === 7 && d.getHours() * 60 + d.getMinutes() > now.getHours() * 60 + now.getMinutes()) firstId = m.id
                    console.warn("STAMP", JSON.stringify(c.name), c.id, m.id, m.kind || "message", d.toString(), "cal", cal,
                                 "|", conversation.stamp(m.time), "|", conversation.dayLabel(m.time))
                }
                console.warn("STAMP chat", JSON.stringify(c.name), "messages", ms.length, "now", now.toString())
            }
            step++
        }
    }
    ]
}
