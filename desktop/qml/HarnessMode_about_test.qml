// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --about-test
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

    Timer {
        running: Qt.application.arguments.indexOf("--about-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("about"); settingsBackend.checkForUpdates() }
            else if (st === 2) { console.warn("ABOUT", settingsBackend.updateJson, JSON.stringify(needSettings().cardRowsForTest("Version"))); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/about-latest.png")) }
            else if (st === 3) settingsBackend.updateJson = JSON.stringify({ state: "available", checkedAt: Date.now(), latest: "0.2.0", url: "https://github.com/RandyNorthrup/ost/releases" })
            else if (st === 4) { console.warn("ABOUT", settingsBackend.updateJson); window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/about-update.png")) }
            else if (st > 5) Qt.quit()
        }
    }
    ]
}
