// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --accounts-test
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

    // --accounts-test: Settings ▸ Accounts and orgs (captured; nothing
    // pressed). Logs ACCOUNTS lines.
    Timer {
        running: Qt.application.arguments.indexOf("--accounts-test") >= 0 && backend.signedIn && backend.orgName.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("accounts") }
            else if (step === 1) { console.warn("ACCOUNTS", backend.userName, backend.userMail, backend.orgName); window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-accounts.png"))) }
            else { Qt.quit(); return }
            step++
        }
    }
    ]
}
