// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --settings-test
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
    id: root
    /// The window's theme, typed: read it as root.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --settings-test: switch the theme and back, read the receipts
    // setting from Teams, list audio devices.
    Timer {
        running: Qt.application.arguments.indexOf("--settings-test") >= 0 && backend.signedIn
        interval: 1500
        property int step: 0
        property string before: ""
        repeat: true
        onTriggered: {
            // (The first ask has the devices looked for; step 2 shows them.)
            if (step === 0) { before = settingsBackend.themeMode; settingsBackend.setSetting("theme", "dark"); callBackend.audioDevices() }
            else if (step === 1) {
                console.warn("SETTINGS theme", settingsBackend.themeMode, "dark", root.th.dark, "saved", settingsBackend.setting("theme"))
                settingsBackend.setSetting("theme", before)
                settingsBackend.loadReadReceipts()
            } else if (step === 2) {
                const d = JSON.parse(callBackend.audioDevices())
                console.warn("SETTINGS restored", settingsBackend.themeMode, "receipts", settingsBackend.readReceipts, "mics", d.inputs.length, "speakers", d.outputs.length)
                Qt.quit()
            }
            step++
        }
    }
    ]
}
