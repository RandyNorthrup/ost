// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tab-cleanup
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

    // --tab-cleanup=<name|name…> with --open-chat=<chat or channel id>:
    // remove those tabs (Teams' Remove: the thread property to null), one
    // every 5 s, logging TABCLEANUP lines; quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--tab-cleanup=")) && backend.signedIn
        interval: 5000; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--open-chat"), names = arg("--tab-cleanup").split("|")
            if (chatBackend.currentChatId !== id) {
                const ch = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).reduce((a, t) => a.concat(t.channels || []), []).find(c => c.id === id)
                chatBackend.selectChat(id, ch ? ch.name : ""); return
            }
            if (step === 0) { step++; return }
            const left = names.filter(n => conversation.channelTabs.some(t => t.name === n))
            console.warn("TABCLEANUP", appHostBackend.channelTabResult, "left", JSON.stringify(left))
            if (!left.length || step > 30) { Qt.quit(); return }
            conversation.tabChangeForTest("remove", left[0], "")
            step++
        }
    }
    ]
}
