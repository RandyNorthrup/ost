// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chat-menu-test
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

    // --chat-menu-test=<chat id> --shots=<dir>: the chat's menu (cm-menu),
    // Open in new window (cm-window), Manage apps (cm-apps), Set workflows
    // (cm-workflows), the Remove chat history question (cm-remove,
    // cancelled), the chat's header menu (cm-header, its items logged) and,
    // for a meeting chat, Report a concern (cm-report,
    // closed unsent); the people tagged for Notify when available are logged.
    // Nothing is changed; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--chat-menu-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property var win: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--chat-menu-test=")) || "").slice(17)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const row = chatList.rowsForTest[id]
            const chat = chatList.chats.find(c => c.id === id) || {}
            if (step === 0) { if (!row) return; row.openMenu(40, 30) }
            else if (step === 1) { console.warn("CM tagged", JSON.stringify(chatList.notifyTagged)); shot("cm-menu") }
            else if (step === 2) { row.closeMenuForTest(); win = window.openChatWindow(id, chat.name, chat.peerMri || "", "") }
            else if (step === 5) { console.warn("CM window", win.messages.length); win.contentItem.grabToImage(r => r.saveToFile(dir + "cm-window.png")) }
            else if (step === 6) { win.close(); chatList.manageChatApps(id, chat.name) }
            else if (step === 9) { console.warn("CM apps", JSON.stringify(conversation.chatAppsForTest().apps.map(a => [a.name, a.state, a.id]))); shot("cm-apps") }
            else if (step === 10) workflowsDialog.startChat(id, chat.name)
            else if (step === 13) { console.warn("CM workflows", workflowsDialog.url.replace(/userId=[^&]*/, "userId=X").replace(/tenantId=[^&]*/, "tenantId=X")); shot("cm-workflows") }
            else if (step === 14) { workflowsDialog.close(); row.removeHistoryForTest().open() }
            else if (step === 15) shot("cm-remove")
            else if (step === 16) { row.removeHistoryForTest().close(); chatBackend.selectChat(id, chat.name) }
            else if (step === 19) conversation.chatMenuForTest().open()
            else if (step === 20) { console.warn("CM header", JSON.stringify(conversation.chatMenuForTest().items.map(i => i.separator ? "|" : i.label + (i.keys ? " " + i.keys : "")))); shot("cm-header") }
            else if (step === 21) { conversation.chatMenuForTest().close(); if (chatList.isMeeting(chat)) chatList.reportMeetingChat(id); else Qt.quit() }
            else if (step === 24) { const d = chatList.chatReportForTest(); console.warn("CM report", JSON.stringify(d.meeting), JSON.stringify(d.people), d.chatIcal ? "ical" : "no-ical"); shot("cm-report") }
            else if (step === 25) { chatList.chatReportForTest().close(); Qt.quit() }
            step++
        }
    }
    ]
}
