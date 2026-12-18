// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --preload-loop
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

    // --preload-loop=<n> (TASK-0518): making the call window, the pre-join
    // and Calendar (as lazyPreload made all three before TASK-0492), n
    // times: each round waits for
    // the three to be made, logs PRELOAD <round> (and how long each took to
    // make, ms), destroys them, switches chats for a second (their messages
    // and the calendar's data come in meanwhile) and makes them again, one
    // per tick, as lazyPreload does. Ends with PRELOAD done and quits.
    Timer {
        readonly property int rounds: parseInt((Qt.application.arguments.find(a => a.startsWith("--preload-loop=")) || "--preload-loop=0").slice(15))
        readonly property var holders: [callWindowHolder, preJoinHolder, calendarHolder]
        running: Qt.application.arguments.some(a => a.startsWith("--preload-loop=")) && rounds > 0 && backend.signedIn && chatList.chats.length > 1
        interval: 100; repeat: true
        property int round: 0
        property int ticks: 0
        property var took: []
        onTriggered: {
            ticks++
            const made = holders.every(h => h.status === Loader.Ready || h.status === Loader.Error)
            if (round > 0 && !made) {
                if (ticks <= 10) {
                    if (ticks % 2 === 0) { const c = chatList.chats[(round + ticks) % Math.min(chatList.chats.length, 6)]; chatBackend.selectChat(c.id, c.name) }
                    return
                }
                const h = holders.find(h => !h.active)
                if (h) took = took.concat([h.preload()])
                return
            }
            if (!made) return
            console.warn("PRELOAD", round, holders.map(h => h.status).join(","), "ms", JSON.stringify(took))
            ticks = 0
            took = []
            if (++round >= rounds) { console.warn("PRELOAD done", round); Qt.quit(); return }
            for (const h of holders) h.active = false
            gc()
        }
    }
    ]
}
