// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --call-encryption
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

    // --call-encryption: with --call-test (or --call-out) in a 1:1 call,
    // 4 s after it connects open the encryption card under the bar's shield
    // (Teams' Encryption status) and capture it (`-encryption.png`); logs
    // ENCRYPTION lines (end-to-end encrypted or not, the numbers).
    Timer {
        id: encryptionTest
        running: Qt.application.arguments.indexOf("--call-encryption") >= 0 && callBackend.callState === "connected"
        interval: 4000
        onTriggered: {
            needCallWindow().encryptionCardForTest()
            console.warn("ENCRYPTION e2ee", needCallWindow().e2ee, "numbers", JSON.stringify(needCallWindow().e2eeNumbers))
            encryptionShot.start()
        }
    }
    ]
}
