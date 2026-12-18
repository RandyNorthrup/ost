// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --ddv-test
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

    // --ddv-test=<connection string> (TASK-0147): Settings ▸ Privacy ▸ View
    // Diagnostic Data ▸ Manage: data viewing on, Connect to that viewer,
    // then after the update check (sent 20 s after start) data viewing off
    // again. DDV lines; -ddv-*.png.
    Timer {
        readonly property string conn: (Qt.application.arguments.find(a => a.startsWith("--ddv-test=")) || "").slice(11)
        running: conn !== "" && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-ddv-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("privacy") }
            else if (step === 1) { console.warn("DDV cards", JSON.stringify(needSettings().cardsForTest().filter(c => /Diagnostic|screen locks/.test(c[2])))); shot("privacy") }
            else if (step === 2) { needSettings().pageForTest("privacy", "ddv"); backend.loadDdv() }
            else if (step === 3) { console.warn("DDV page", callBackend.ddvJson); shot("page-off"); backend.setDdvEnabled(true) }
            else if (step === 4) { shot("page-on"); backend.connectDdv(conn) }
            else if (step === 7) { backend.loadDdv(); console.warn("DDV connected", callBackend.ddvJson); shot("connected") }
            else if (step === 20) { backend.loadDdv(); console.warn("DDV later", callBackend.ddvJson); shot("later") }
            else if (step === 21) { backend.setDdvEnabled(false); console.warn("DDV off", callBackend.ddvJson) }
            else if (step > 22) { Qt.quit(); return }
            step++
        }
    }
    ]
}
