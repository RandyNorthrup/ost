// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --premium-pill-test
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

    // --premium-pill-test: the title bar's Premium pill against Teams'
    // rule (only from 1280 px wide and 120 s on): PILL lines with the
    // title bar's width and whether the pill shows, early (75% and 100%
    // zoom), then after 120 s at 100%, 80% and 75% (a 1000 px window's
    // title bar is then 1000, 1250 and 1333 wide). Pictures in /tmp/act.
    Timer {
        running: Qt.application.arguments.indexOf("--premium-pill-test") >= 0 && backend.signedIn
        interval: 5000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const log = n => console.warn("PILL", n, "width", titleBar.width, "zoom", window.zoomPercent, "pill", titleBar.premiumPill, "shown", titleBar.premiumPillShown)
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile("/tmp/act/pill-" + n + ".png"))
            if (st === 1) { window.setZoom(75); log("early-75"); shot("early-75") }
            else if (st === 2) { window.setZoom(100); log("early-100") }
            else if (st === 26) { log("late-100"); shot("late-100") }
            else if (st === 27) window.setZoom(80)
            else if (st === 28) { log("late-80"); shot("late-80") }
            else if (st === 29) window.setZoom(75)
            else if (st === 30) { log("late-75"); shot("late-75") }
            else if (st === 31) { window.setZoom(100); Qt.quit() }
        }
    }
    ]
}
