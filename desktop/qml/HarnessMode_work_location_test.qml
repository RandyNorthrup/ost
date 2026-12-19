// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --work-location-test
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

    // --work-location-test: Settings ▸ Privacy's Manage my work location
    // with the work-location detection policy (WORKLOC lines): the card,
    // its "Why set my work location automatically?" dialog, then Manage
    // stationary location and its building list. Pictures in /tmp/act.
    Timer {
        running: Qt.application.arguments.indexOf("--work-location-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/workloc-" + n + ".png"))
            if (st === 0) { rail.current = "settings"; needSettings().pageForTest("privacy") }
            else if (st === 2) { console.warn("WORKLOC card", needSettings().workLocationForTest("")); shot("card") }
            else if (st === 3) needSettings().workLocationForTest("dialog")
            else if (st === 4) shot("dialog")
            else if (st === 5) { needSettings().workLocationForTest("closeDialog"); needSettings().pageForTest("privacy", "stationary") }
            else if (st === 7) { console.warn("WORKLOC stationary", backend.buildingsJson); shot("stationary") }
            else if (st === 8) needSettings().workLocationForTest("list")
            else if (st === 9) shot("list")
            // --work-location-off: turn the automatic work location off,
            // then read it back from the chat service.
            else if (st === 10 && Qt.application.arguments.indexOf("--work-location-off") >= 0) { needSettings().pageForTest("privacy"); needSettings().workLocationForTest("off") }
            else if (st === 13 && Qt.application.arguments.indexOf("--work-location-off") >= 0) settingsBackend.loadSettings()
            else if (st === 15 && Qt.application.arguments.indexOf("--work-location-off") >= 0) { console.warn("WORKLOC after off", JSON.stringify((JSON.parse(settingsBackend.settingsJson).props || {}).placesSettings), JSON.parse(needSettings().workLocationForTest("")).autoOn); shot("off") }
            else if (st > 9 && (st > 15 || Qt.application.arguments.indexOf("--work-location-off") < 0)) Qt.quit()
        }
    }
    ]
}
