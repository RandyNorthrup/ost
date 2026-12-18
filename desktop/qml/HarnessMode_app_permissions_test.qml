// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-permissions-test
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

    // --app-permissions-test --shots=<dir>: Settings ▸ App permissions (its
    // apps, Teams' rule), Bookable desks opened (ap-open). Logs APPPERMS.
    Timer {
        running: Qt.application.arguments.indexOf("--app-permissions-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) rail.current = "settings"
            else if (step === 1) needSettings().pageForTest("apppermissions")
            else if (step === 4) { console.warn("APPPERMS", JSON.stringify(needSettings().appPermsForTest())); shot("ap-list") }
            else if (step === 5) needSettings().openAppPermForTest("Bookable desks")
            else if (step === 6) shot("ap-open")
            else if (step === 7) Qt.quit()
            step++
        }
    }
    ]
}
