// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --remove-history-test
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

    // --remove-history-test=<chat id>: open the chat, show Teams' "Remove
    // chat history?" from its header menu, remove it, and log whether the
    // list still shows it and which chat is open ("-rmhist-<n>.png").
    Timer {
        readonly property string target: (Qt.application.arguments.find(a => a.startsWith("--remove-history-test=")) || "").slice(22)
        running: target.length > 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const grab = n => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rmhist-" + n + ".png")))
            const listed = () => chatList.chats.some(c => c.id === target && !c.hidden)
            step++
            if (step === 2) { console.warn("RMHIST listed", listed()); chatBackend.selectChat(target, (chatList.chats.find(c => c.id === target) || {}).name || "") }
            else if (step === 4) { console.warn("RMHIST open", chatBackend.currentChatId, "messages", (JSON.parse(chatBackend.messagesJson || "[]")).length); grab("chat"); conversation.removeHistoryForTest().open() }
            else if (step === 5) grab("dialog")
            else if (step === 6) { conversation.removeHistoryForTest().close(); chatBackend.removeChatHistory(target) }
            else if (step === 9) { console.warn("RMHIST after listed", listed(), "open", chatBackend.currentChatId); grab("after") }
            else if (step === 30) { console.warn("RMHIST later listed", listed()); Qt.quit() }
        }
    }
    ]
}
