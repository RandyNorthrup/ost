// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tile-demote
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

    // --tile-demote=<name start> ("~" for spaces), as the organizer: make
    // that person an attendee once they're in (Teams' attendee view of the
    // tile menus, on their side).
    Timer {
        readonly property string who: (Qt.application.arguments.find(a => a.startsWith("--tile-demote=")) || "").slice(14).replace(/~/g, " ")
        running: who.length > 0 && callBackend.callState === "connected" && !done
        interval: 2000; repeat: true
        property bool done: false
        onTriggered: {
            const p = (needCallWindow().others || []).find(o => (o.name || "").indexOf(who) === 0)
            if (!p) return
            console.warn("TILE demote", p.name, p.role)
            if ((p.role || "").toLowerCase() !== "attendee") needCallWindow().participantAction("attendee", p.id, p.name || "", "")
            done = true
        }
    }
    ]
}
