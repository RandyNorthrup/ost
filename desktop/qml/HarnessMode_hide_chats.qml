// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --hide-chats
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

    // --hide-chats=<name>|<name>… (~ for spaces): each chat of the list
    // with exactly that name: its ··· menu (logged: Teams offers Hide
    // there), then Hide as the menu's item does (unpinnedTime and
    // historyHiddenTime); HIDECHATS lines with what the list keeps after.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--hide-chats=")) && backend.signedIn && chatList.chats.length > 0
        interval: 2500; repeat: true
        property int step: 0
        property var targets: []
        onTriggered: {
            const st = step++
            const names = Qt.application.arguments.find(a => a.startsWith("--hide-chats=")).slice(13).replace(/~/g, " ").split("|")
            const log = (...a) => console.warn("HIDECHATS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (st === 0) {
                rail.current = "chat"
                targets = chatList.chats.filter(c => names.indexOf(c.name) >= 0).map(c => ({ id: c.id, name: c.name, hidden: !!c.hidden }))
                log("found", targets)
                if (targets.length === 0) Qt.quit()
            } else if (st <= targets.length * 2) {
                const t = targets[Math.floor((st - 1) / 2)]
                if ((st - 1) % 2 === 0) {
                    chatList.openRowMenuForTest(t.id)
                    const r = chatList.rowsForTest[t.id]
                    log("menu", t.name, r ? JSON.stringify(r.menuItemsForTest().map(i => i.label || "-")) : "row not shown")
                } else {
                    chatList.closeRowMenuForTest()
                    if (!t.hidden) { chatBackend.setChatHidden(t.id, true); log("hide", t.name, t.id) }
                }
            } else if (st === targets.length * 2 + 4) {
                log("after", chatList.chats.filter(c => names.indexOf(c.name) >= 0).map(c => ({ name: c.name, hidden: !!c.hidden })))
                Qt.quit()
            }
        }
    }
    ]
}
