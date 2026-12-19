// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --remove-history-check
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

    // --remove-history-check=<chat id>: open the chat and log the messages
    // shown (after Remove chat history only the newer ones).
    Timer {
        readonly property string target: (Qt.application.arguments.find(a => a.startsWith("--remove-history-check=")) || "").slice(23)
        running: target.length > 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            step++
            const channel = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === target)
            if (step === 2) chatBackend.selectChat(target, (chatList.chats.find(c => c.id === target) || channel || {}).name || "")
            else if (step === 5) {
                console.warn("RMHIST check", JSON.stringify((JSON.parse(chatBackend.messagesJson || "[]")).map(m => (m.text || m.content || "").slice(0, 60))), "layout", conversation.channelLayout, "threads", conversation.threadsLayout, "banner", appBanner.kind)
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-rmhist-check.png")))
            }
            else if (step === 7) Qt.quit()
        }
    }
    ]
}
