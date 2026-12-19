// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --room-shot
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

    // --room-shot: in room mode, capture the home screen 15 s after it
    // shows (/tmp/act/room-home.png) and log ROOMHOME (QR size, today's
    // meetings).
    Timer {
        running: backend.roomMode && backend.signedIn && Qt.application.arguments.indexOf("--room-shot") >= 0
        interval: 15000
        onTriggered: {
            console.warn("ROOMHOME qr", backend.roomQr.split("\n").length, "events", roomHome.today.length, JSON.stringify(roomHome.today.map(e => [e.subject, e.start_utc, !!e.join_url])))
            roomHome.grabToImage(r => r.saveToFile("/tmp/act/room-home.png"))
        }
    }
    ]
}
