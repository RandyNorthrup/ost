// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --room-remote-test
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

    // --room-remote-test (TASK-0273): Teams' cast flow with no content —
    // a Meet now titled with the first nearby room, joined with devices
    // off, the room added with its beacon code — then the
    // --cast-room-remote checks below once in.
    Timer {
        running: Qt.application.arguments.indexOf("--room-remote-test") >= 0 && backend.signedIn && !done
        interval: 2000; repeat: true
        property bool done: false
        property int step: 0
        onTriggered: {
            step++
            const n = JSON.parse(callBackend.nearbyRooms(true) || "{}")
            const r = (n.rooms || [])[0]
            console.warn("RRTEST nearby", JSON.stringify(n.rooms || []))
            if (r && step > 2) { done = true; callBackend.nearbyRooms(false); window.startCast({ room: { mri: r.mri, name: r.name }, content: { kind: "none" } }) }
            else if (step > 60) { console.warn("RRTEST no room"); done = true }
        }
    }
    ]
}
