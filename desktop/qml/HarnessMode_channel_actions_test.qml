// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-actions-test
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

    // --channel-actions-test with --open-chat=<channel id>: Manage
    // notifications All, then back to @mentions and replies; Hide, then
    // Show; Copy link (held 20 s for wl-paste). Each state is logged from
    // the reloaded team list.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-actions-test") >= 0 && backend.signedIn
        interval: 4000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) chatBackend.selectChat(ch.id, ch.name)
                return
            }
            if (!conversation.teamName) return
            const c = () => JSON.stringify({ notify: conversation.channelInfo.notify, shown: conversation.channelInfo.shown })
            const act = (op, arg) => chatBackend.channelAction(op, conversation.teamId, id, arg || "")
            if (step === 0) { console.warn("CACT start", c()); act("notify", "all") }
            else if (step === 2) { console.warn("CACT after all", c(), chatBackend.channelActionResult); act("notify", "mentions") }
            else if (step === 4) { console.warn("CACT after mentions", c(), chatBackend.channelActionResult); act("hide") }
            else if (step === 6) { console.warn("CACT after hide", c(), chatBackend.channelActionResult); act("show") }
            else if (step === 8) { console.warn("CACT after show", c(), chatBackend.channelActionResult); act("copy-link", conversation.chatName); console.warn("CACT copied") }
            else if (step === 14) Qt.quit()
            step++
        }
    }
    ]
}
