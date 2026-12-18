// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-menu-test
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

    // --channel-menu-test with --open-chat=<channel id> --shots=<dir>: the
    // channel header's ··· (cmenu.png), Manage notifications (cnotify.png),
    // Customize (ccustom.png), Edit channel (cedit.png) and Get email
    // address (cemail.png); then quit.
    Timer {
        running: Qt.application.arguments.indexOf("--channel-menu-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) chatBackend.selectChat(ch.id, ch.name)
                return
            }
            const cm = conversation.channelMenuForTest2()
            if (step === 0) { if (!conversation.teamName) return; console.warn("CMENU channel", JSON.stringify(conversation.channelInfo)); cm.show(conversation, conversation.width - 43 + 32 + 6.3 - cm.menu.implicitWidth, 61 + 4.9 - 14) }
            else if (step === 1) shot("cmenu")
            else if (step === 2) cm.openNotifyForTest()
            else if (step === 3) shot("cnotify")
            else if (step === 4) { cm.closeAllForTest(); cm.customizeForTest() }
            else if (step === 6) shot("ccustom")
            else if (step === 7) { cm.closeAllForTest(); cm.editForTest() }
            else if (step === 8) shot("cedit")
            else if (step === 9) { cm.closeAllForTest(); cm.emailForTest() }
            else if (step === 11) { console.warn("CMENU email", chatBackend.channelActionResult); shot("cemail") }
            else if (step === 12) { cm.closeAllForTest(); Qt.quit() }
            step++
        }
    }
    ]
}
