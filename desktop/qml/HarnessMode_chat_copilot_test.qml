// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chat-copilot-test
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

    // --chat-copilot-test=<chat> (~ for spaces; TASK-0260): the chat's
    // header Open Copilot and its pane with the Copilot app, logged as
    // COPILOTTEST and shot (-chat-copilot.png); the pane stays open for a
    // look (--chat-copilot-quit closes it and quits). =thread:<channel>
    // opens that Threads channel's newest thread and its Copilot.
    Timer {
        readonly property string arg: (Qt.application.arguments.find(a => a.startsWith("--chat-copilot-test=")) || "").slice(20).replace(/~/g, " ")
        readonly property bool threadMode: arg.indexOf("thread:") === 0
        readonly property string target: threadMode ? arg.slice(7) : arg
        running: arg.length > 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property int waited: 0
        onTriggered: {
            const log = (...a) => console.warn("COPILOTTEST", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const pane = threadMode ? threadsPane.copilotForTest() : chatCopilot
            if (step === 0) {
                if (threadMode) {
                    const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                    let ch = null
                    for (const t of teams) { ch = (t.channels || []).find(c => c.name === target) || null; if (ch) break }
                    if (!ch) { log("no channel", target); Qt.quit(); return }
                    rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name)
                } else {
                    const c = chatList.chats.find(c => c.name === target) || chatList.chats.find(c => c.name.indexOf(target) >= 0)
                    if (!c) { log("no chat", target); Qt.quit(); return }
                    rail.current = "chat"; chatBackend.selectChat(c.id, c.name)
                }
            } else if (step === 3) {
                log("state", { gate: JSON.parse(chatBackend.composeCopilotJson || "{}"), button: conversation.copilotButton, meeting: conversation.isMeetingChat, width: conversation.width })
                if (threadMode) {
                    const t = threadsPane.threads.length ? threadsPane.threads : []
                    if (!t.length && waited++ < 10) return
                    waited = 0
                    if (!t.length) { log("no threads"); Qt.quit(); return }
                    threadsPane.channelId = chatBackend.currentChatId
                    threadsPane.openThread(t[0].id)
                } else if (!conversation.copilotButton) { log("no Copilot button"); if (Qt.application.arguments.indexOf("--chat-copilot-quit") >= 0) Qt.quit(); return }
                else conversation.toggleCopilot()
            } else if (step === 5 && threadMode) {
                log("thread", threadsPane.rootId, threadsPane.copilotAvailable)
                threadsPane.copilotOpen = true
            } else if (step === 6) {
                const app = pane.appForTest()
                const ev = app ? app.hostEvents : []
                if ((!app || ev.indexOf("ChatReady") < 0) && waited++ < 30) return
                waited = 0
                log("pane", { open: pane.open, x: pane.mapToItem(window.contentItem, 0, 0).x, w: pane.width, h: pane.height, request: pane.request,
                              url: pane.launch ? pane.launch.url.split("?")[0] : "", context: pane.launch ? pane.launch.contextualChat : null, events: ev })
                log("app context", app ? app.contextForTest() : null)
                if (!threadMode) log("conversation", { width: conversation.width, copilotOpen: conversation.copilotOpen })
                else log("thread pane", { width: threadsPane.width, x: threadsPane.mapToItem(window.contentItem, 0, 0).x })
            } else if (step === 9) {
                window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-chat-copilot.png")))
                log("shot")
            } else if (step === 10) {
                if (Qt.application.arguments.indexOf("--chat-copilot-quit") < 0) { stop(); return }
                if (threadMode) threadsPane.copilotOpen = false; else conversation.toggleCopilot()
            } else if (step === 11) {
                log("closed", { pane: pane.open, conversation: conversation.width })
                Qt.quit(); return
            }
            step++
        }
    }
    ]
}
