// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --copilot-history-test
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

    // --copilot-history-test=<chat name> [--shots=dir] (TASK-0365): open
    // that chat, its More chat options (logged and shot), then View Copilot
    // history (shot). Nothing is changed; quit.
    Timer {
        readonly property string target: (Qt.application.arguments.find(a => a.startsWith("--copilot-history-test=")) || "").slice(23)
        running: target.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "history-" + n + ".png"))
            const st = step++
            if (st === 0) { const c = chatList.chats.find(c => c.name === target); if (c) chatList.chatSelected(c.id, c.name) }
            else if (st === 2) { conversation.chatMenuForTest().open(); console.warn("HISTORY menu", conversation.copilotButton, JSON.stringify(conversation.chatMenuForTest().items.map(i => i.separator ? "|" : i.label))) }
            else if (st === 3) shot("menu")
            else if (st === 4) { conversation.chatMenuForTest().close(); conversation.copilotHistoryOpen = true }
            else if (st === 6) shot("pane")
            else if (st === 7) Qt.quit()
        }
    }
    ]
}
