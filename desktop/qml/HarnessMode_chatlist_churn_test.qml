// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-churn-test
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

    // --chatlist-churn-test=<n>: n chat-list updates in a row, as a burst
    // of hides and unhides from another client brings them, without
    // touching the server: every 100 ms one listed chat is hidden, then
    // shown again, in the list handed to QML. CHURN lines report progress
    // (measure the process' memory alongside); a garbage collection
    // follows the last one, and with --shots=<dir> a picture of the window
    // (churn.png).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--chatlist-churn-test=")) && backend.signedIn && chatList.chats.length > 0
        interval: 100; repeat: true
        property int step: 0
        onTriggered: {
            const n = parseInt(Qt.application.arguments.find(a => a.startsWith("--chatlist-churn-test=")).slice(22)) || 200
            const st = step++
            if (st === 0) rail.current = "chat"
            if (st >= n) {
                if (st === n) { gc(); console.warn("CHURN done", n, "rows", Object.keys(chatList.rowsForTest).length) }
                const shots = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "").slice(8)
                if (st === n + 20 && shots) window.contentItem.grabToImage(r => r.saveToFile(shots + "/churn.png"))
                return
            }
            const list = JSON.parse(chatBackend.chatsJson || "[]")
            const shown = list.filter(c => !c.unlisted && !c.isSelf)
            if (!shown.length) return
            const c = shown[Math.floor(st / 2) % shown.length]
            c.hidden = !c.hidden
            chatBackend.chatsJson = JSON.stringify(list)
            if (st % 50 === 0) console.warn("CHURN", st, "rows", Object.keys(chatList.rowsForTest).length)
        }
    }
    ]
}
