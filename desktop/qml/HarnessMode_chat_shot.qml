// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chat-shot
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

    // --chat-shot --open-chat=<id>: open that chat and capture it once its
    // messages are in (renderer comparisons).
    Timer {
        running: Qt.application.arguments.indexOf("--chat-shot") >= 0 && chatList.chats.length > 1
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            if (step === 0) { const c = chatList.chats.find(c => c.id === want) || chatList.chats[0]; chatBackend.selectChat(c.id, c.name) }
            else if (step === 3) window.contentItem.grabToImage(r => r.saveToFile(window.shotPath))
            else if (step === 4) Qt.quit()
            step++
        }
    },

    // --chat-shot with --open-chat=<id> --shots=<dir>: open the chat,
    // capture it once it has loaded (chat.png) and quit. --jump=<text>
    // brings the newest loaded message containing <text> into view first.
    Timer {
        running: Qt.application.arguments.indexOf("--chat-shot") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const jump = (Qt.application.arguments.find(a => a.startsWith("--jump=")) || "").slice(7)
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, "OST chat"); return }
            if (step === 1 && jump) {
                const m = (chatBackend.messagesJson ? JSON.parse(chatBackend.messagesJson) : []).filter(m => JSON.stringify(m).indexOf(jump) >= 0).pop()
                console.warn("chat-shot jump:", jump, m ? m.id : "not loaded")
                if (m) conversation.jumpToMessage(m.id)
            }
            if (step === 2) window.contentItem.grabToImage(r => r.saveToFile(dir + "chat.png"))
            else if (step === 3) Qt.quit()
            step++
        }
    }
    ]
}
