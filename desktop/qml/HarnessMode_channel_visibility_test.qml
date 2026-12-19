// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-visibility-test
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

    // --channel-visibility-test=hide|show with --open-chat=<channel id>:
    // hide or show the channel, log the list after 15 s and quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--channel-visibility-test=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const op = (Qt.application.arguments.find(a => a.startsWith("--channel-visibility-test=")) || "").slice(26)
            const team = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => (t.channels || []).some(c => c.id === id))
            if (!team) return
            const ch = team.channels.find(c => c.id === id)
            if (step === 0) { console.warn("CVIS before", ch.shown); chatBackend.channelAction(op, team.id, id, "") }
            else if (step === 5) chatBackend.channelAction("notify-load", team.id, id, "")
            else if (step === 6) { console.warn("CVIS after", ch.shown, chatBackend.channelActionResult); Qt.quit() }
            step++
        }
    }
    ]
}
