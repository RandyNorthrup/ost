// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --hands-log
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

    // --hands-log (with --join-test; TASK-0597): the call window's raised
    // hands as numbered, logged whenever they change (HANDS lines: name,
    // number and the service's rank).
    Timer {
        running: Qt.application.arguments.indexOf("--hands-log") >= 0 && callBackend.callState === "connected"
        interval: 1000; repeat: true
        property string last: ""
        onTriggered: {
            const w = needCallWindow()
            const now = JSON.stringify(w.hands.map((id, i) => { var p = w.roster.find(r => r.id === id) || {}; return [i + 1, p.name, p.hand_rank] }))
            if (now !== last) { last = now; console.warn("HANDS", now) }
        }
    }
    ]
}
