// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --table-test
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

    // --table-test --open-chat=<id> [--table-send]: in the compose box, the
    // formatting bar's Insert table grid (3x2 hovered), a 3x2 table filled
    // by Tab, Insert column or row and Delete menus, a row added and the
    // export logged; --table-send sends it as "OST TEST 112" and captures
    // how it shows.
    Timer {
        running: Qt.application.arguments.indexOf("--table-test") >= 0 && chatList.chats.length > 1
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const send = Qt.application.arguments.indexOf("--table-send") >= 0
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("TABLE", tag, JSON.stringify(x))
            if (step === 0) { const ch = chatList.chats.find(c => c.id === want); if (!ch) { log("no chat", want); Qt.quit(); return } chatBackend.selectChat(ch.id, ch.name) }
            const c = conversation.composeForTest()
            if (step === 2) { c.formatting = true; c.clearForTest() }
            else if (step === 3) c.formatBarForTest().openOverflowForTest()
            else if (step === 4) c.formatBarForTest().tableGridForTest(3, 2)
            else if (step === 5) cap("grid")
            else if (step === 6) { c.formatBarForTest().closeTablePopupsForTest(); c.tableForTest(3, 2) }
            else if (step === 7) { c.tableFillForTest(["OST TEST 112", "b", "c", "1", "2", "3"]); log("state", c.richState) }
            else if (step === 8) cap("table")
            else if (step === 9) { c.formatBarForTest().openOverflowForTest(); c.formatBarForTest().tableMenuForTest(true) }
            else if (step === 10) cap("insert-menu")
            else if (step === 11) c.formatBarForTest().tableMenuForTest(false)
            else if (step === 12) cap("delete-menu")
            else if (step === 13) { c.formatBarForTest().closeTablePopupsForTest(); c.tableOpForTest("table-row-below"); c.tableOpForTest("table-del-row") }
            else if (step === 14) log("export", c.exportForTest())
            else if (step === 15 && !send) { c.clearForTest(); Qt.quit() }
            else if (step === 15) conversation.sendForTest()
            else if (step === 18) { const m = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.mine).pop(); log("sent", m ? { text: m.text, html: m.html } : null); cap("sent") }
            else if (step === 19) Qt.quit()
            step++
        }
    }
    ]
}
