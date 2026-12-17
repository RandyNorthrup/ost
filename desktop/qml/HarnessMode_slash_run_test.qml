// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --slash-run-test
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

    // --slash-run-test (TASK-0632): Teams' commands as they run: /goto
    // enters go-to mode; /busy and /available reach the presence service
    // (the status pushed back), then Reset status. SLASHRUN lines. /chat and
    // /call aren't run (a message or a ring).
    Timer {
        running: Qt.application.arguments.indexOf("--slash-run-test") >= 0 && backend.signedIn && backend.userMail.length > 0
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            var st = step++
            var log = function () { console.warn("SLASHRUN", Array.prototype.slice.call(arguments).map(function (x) { return typeof x === "string" ? x : JSON.stringify(x) }).join(" ")) }
            var cmd = function (name) { return titleBar.slashBuiltins.find(function (c) { return c.name === name }) }
            if (st === 0) { titleBar.showCommands(); log("commands", titleBar.slashMatches.map(function (m) { return m.name || m.title || "" })) }
            else if (st === 1) titleBar.runSlash(cmd("goto"))
            else if (st === 2) { log("goto", titleBar.gotoOn); titleBar.leaveGoto() }
            else if (st === 3) { log("before", titleBar.presence); titleBar.runSlash(cmd("busy")) }
            else if (st === 6) { log("busy", titleBar.presence, "line", titleBar.slashDone); titleBar.leaveSlash() }
            else if (st === 7) titleBar.runSlash(cmd("available"))
            else if (st === 10) { log("available", titleBar.presence, "line", titleBar.slashDone); titleBar.leaveSlash(); backend.setMyStatus("Reset") }
            else if (st === 13) { log("reset", titleBar.presence); log("done"); Qt.quit() }
        }
    }
    ]
}
