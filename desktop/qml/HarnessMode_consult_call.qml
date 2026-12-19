// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --consult-call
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

    // --consult-call=<oid>: with --call-test --remote-hangup, 5 s after a
    // 1:1 call connects consult that person by call (Teams' Consult ▸ Start
    // a call: this call held, a second one placed); once they answer,
    // --consult-transfer transfers this call to them (replacing the consult
    // call), --consult-merge merges both calls, else the consult is ended
    // after 20 s and this call resumed. CONSULT lines (`-consult-*.png`).
    Timer {
        id: consultTest
        readonly property string target: (Qt.application.arguments.find(a => a.startsWith("--consult-call=")) || "").split("=")[1] || ""
        running: target.length > 0 && callBackend.callState === "connected"
        interval: 5000; repeat: true
        property int step: 0
        property int connectedAt: -1
        function cap(t) { needCallWindow().contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-consult-" + t + ".png"))) }
        onTriggered: {
            const c = needCallWindow().consultCall
            console.warn("CONSULT step", step, "state", c ? c.state : "none", "held", callBackend.callHeld, "status", backend.statusText)
            if (step === 0) needCallWindow().consultByCallForTest(target, "Consult target")
            else if (step === 1) cap("calling")
            else if (c && c.state === "connected" && connectedAt < 0) { connectedAt = step; cap("connected") }
            else if (connectedAt >= 0 && step === connectedAt + 2) {
                if (Qt.application.arguments.indexOf("--consult-transfer") >= 0) callBackend.consultTransfer()
                else if (Qt.application.arguments.indexOf("--consult-merge") >= 0) callBackend.consultMerge()
            }
            else if (connectedAt >= 0 && step === connectedAt + 4) cap("after")
            // A transfer or merge under way is left to finish (Teams can
            // take half a minute to act on it); only a plain consult ends.
            else if (connectedAt >= 0 && step === connectedAt + 6 && c && c.state === "connected") callBackend.consultEnd()
            else if (!c && step > 2 && connectedAt < 0 && step > 12) { console.warn("CONSULT never connected"); stop() }
            else if (connectedAt >= 0 && step >= connectedAt + 8 && (!c || step >= connectedAt + 20)) { console.warn("CONSULT done", JSON.stringify(c)); cap("done"); stop() }
            step++
        }
    }
    ]
}
