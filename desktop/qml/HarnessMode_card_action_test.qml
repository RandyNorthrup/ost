// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --card-action-test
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

    // --card-action-test=<button title>[|<input id>=<value>]: in OST group
    // test (or --open-chat=<id>), the newest bot card with that button is
    // pressed as a person would (its inputs filled), and what Teams shows
    // under the card afterwards is logged (CARDACTION lines, card-action.png).
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--card-action-test=")) && backend.signedIn && harness.testGroupChat() !== null
        interval: 2000; repeat: true
        property int step: 0
        property string key: ""
        onTriggered: {
            const log = (...a) => console.warn("CARDACTION", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const spec = Qt.application.arguments.find(a => a.startsWith("--card-action-test=")).slice(19).split("|")
            const title = spec[0]
            const inputs = {}
            for (const kv of spec.slice(1)) { const i = kv.indexOf("="); if (i > 0) inputs[kv.slice(0, i)] = kv.slice(i + 1) }
            switch (step) {
            case 0: {
                const open = Qt.application.arguments.find(a => a.startsWith("--open-chat="))
                const ch = open ? { id: open.slice(12), name: "" } : harness.testGroupChat()
                if (!ch) { harness.stopNoTestChat(); return }
                chatBackend.selectChat(ch.id, ch.name); break
            }
            case 3: {
                const ms = (conversation.messages || []).filter(m => (m.cards || []).some(c => ((c.content || {}).actions || []).some(a => a.title === title)))
                const m = ms.pop()
                if (!m) { log("no card with", title); Qt.quit(); return }
                const index = m.cards.findIndex(c => ((c.content || {}).actions || []).some(a => a.title === title))
                key = m.id + ":" + index
                log("press", title, inputs, conversation.cardActionForTest(m.id, index, title, inputs) || "")
                break
            }
            case 9: log("footer", conversation.cardFooters[key] || null); conversation.jumpToNewest(); break
            case 11: window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-card-action.png"))); log("newest", (conversation.messages || []).slice(-2).map(m => ({ from: m.sender, text: String(m.text || "").slice(0, 160) }))); break
            case 12: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
