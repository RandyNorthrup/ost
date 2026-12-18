// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-notes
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

    // --join-notes (with --join-test, TASK-0212): 10 s after the call
    // connects, the call window's Notes as someone else in the meeting
    // finds them (MEETINGNOTES join lines every 5 s for a minute: how the
    // pane found the notes, e.g. the call's shared link; join-notes-*.png).
    Timer {
        running: Qt.application.arguments.indexOf("--join-notes") >= 0 && callBackend.callState === "connected"
        interval: 5000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const pane = needCallWindow().meetingNotesPaneForTest
            const capCall = tag => needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-join-notes-" + tag + ".png")))
            if (st === 2) needCallWindow().runControl("MeetingDetailsButton")
            else if (st > 2 && st <= 14) {
                console.warn("MEETINGNOTES join", st, callBackend.callState, pane.stateForTest())
                if (st === 4) capCall("open")
                if (st === 12) capCall("ready")
            }
            // Notes this account made in the test are deleted again, near
            // the end of --join-stay (so another person can still open them).
            else if (st === Math.max(15, Math.floor(harness.joinStay * 2 / 5) - 3)) backend.callNotesRequest("cleanup", "notescleanup", JSON.stringify({ prefix: "OST TEST 212" }))
        }
    }
    ]
}
