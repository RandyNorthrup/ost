// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --channel-op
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

    // --channel-op=<op> --channel-team=<team group id> --channel-name=<name>
    // [--channel-arg=<arg>]: run one channel action on the named channel of
    // that team and log the result; quit.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--channel-op=")) && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith("--" + k + "=")) || "").slice(k.length + 3)
            const team = (JSON.parse(chatBackend.teamsJson || "[]").find(t => t.id === arg("channel-team")))
            if (!team) return
            const ch = (team.channels || []).find(c => c.name === arg("channel-name"))
            if (step === 0) { if (!ch) { console.warn("CHANNEL-OP no channel", arg("channel-name")); Qt.quit(); return } chatBackend.channelAction(arg("channel-op"), team.id, ch.id, arg("channel-arg")) }
            else if (step === 3) { console.warn("CHANNEL-OP", chatBackend.channelActionResult); Qt.quit() }
            step++
        }
    }
    ]
}
