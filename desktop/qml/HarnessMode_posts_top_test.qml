// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --posts-top-test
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

    // --posts-top-test=<channel id> --shots=<dir>: See new posts at top
    // (top-list.png), Post in channel there (top-compose.png),
    // Announcement (top-announce.png), then back to new posts at the
    // bottom; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--posts-top-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--posts-top-test=")) || "").slice(17)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => (t.channels || []).some(c => c.id === id))
            if (!team) return
            if (chatBackend.currentChatId !== id) { chatBackend.selectChat(id, "General"); return }
            const c = conversation.composeForTest()
            if (step === 0) chatBackend.channelAction("posts-at-top", team.id, id, "")
            else if (step === 3) { console.warn("TOP", chatBackend.channelPostsAtTop); shot("top-list") }
            else if (step === 4) { conversation.posting = true; c.focusSubject() }
            else if (step === 5) { const cp = conversation.channelPostsForTest(); console.warn("TOPLAYOUT", c.atTop, c.post, c.y, c.height, c.boxHeight, cp.composerY, cp.composerHeight, cp.posting, cp.headerHeightForTest()); shot("top-compose") }
            else if (step === 6) { c.announcement = true }
            else if (step === 7) shot("top-announce")
            else if (step === 8) { c.resetPost(); conversation.posting = false; chatBackend.channelAction("posts-at-bottom", team.id, id, "") }
            else if (step === 11) { console.warn("TOP after", chatBackend.channelPostsAtTop); Qt.quit() }
            step++
        }
    }
    ]
}
