// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tab-window-test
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

    // --tab-window-test=<tab name> with --open-chat=<channel id>
    // --shots=<dir>: open that tab, expand it (expanded.png), collapse it
    // (collapsed.png), reload it, open it in a new window (window.png,
    // logging the window's header actions), close that and quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--tab-window-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        property var popout: null
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const name = (Qt.application.arguments.find(a => a.startsWith("--tab-window-test=")) || "").slice(18)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (ch) chatBackend.selectChat(ch.id, ch.name)
                return
            }
            if (step === 0 && conversation.tabNames.indexOf(name) < 0) return
            const t = conversation.channelTabs.find(x => x.name === name)
            if (!t) return
            if (step === 0) { conversation.tab = name; console.warn("TABWIN menu", JSON.stringify(t.menu.map(e => e.key))) }
            else if (step === 2 && t.menu.some(e => e.key === "expandTab")) conversation.tabActionForTest(name, "expandTab")
            else if (step === 4) { console.warn("TABWIN about", (appHostBackend.appAboutJson || "").slice(0, 300)); console.warn("TABWIN expanded", conversation.tabExpanded, chatList.visible, conversation.x); window.contentItem.grabToImage(r => r.saveToFile(dir + "expanded.png")) }
            else if (step === 5) conversation.tabExpanded = false
            else if (step === 6) { console.warn("TABWIN collapsed", conversation.tabExpanded, chatList.visible, conversation.x); window.contentItem.grabToImage(r => r.saveToFile(dir + "collapsed.png")); if (t.menu.some(e => e.key === "reloadTab")) conversation.tabActionForTest(name, "reloadTab") }
            else if (step === 8 && t.menu.some(e => e.key === "popOut")) { popout = conversation.popOutTab(t) }
            else if (step === 11 && popout) { console.warn("TABWIN window", popout.title, popout.width, popout.height, JSON.stringify(popout.actionsForTest())); popout.contentItem.grabToImage(r => r.saveToFile(dir + "window.png")) }
            else if (step === 12 && popout && popout.tab.can_converse) popout.act("conversation")
            else if (step === 16 && popout) popout.contentItem.grabToImage(r => r.saveToFile(dir + "window-conversation.png"))
            else if (step === 17 && popout) popout.close()
            else if (step === 18) Qt.quit()
            step++
        }
    }
    ]
}
