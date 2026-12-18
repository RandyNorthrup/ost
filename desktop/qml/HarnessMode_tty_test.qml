// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tty-test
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

    // --tty-test: Settings ▸ Accessibility's Teletypewriter (TTY) mode
    // (TASK-0151): the card, turned on (--tty-test=on) or off (=off), the
    // notice Teams shows after a change; TTY lines, -tty-*.png.
    Timer {
        readonly property string arg: Qt.application.arguments.find(a => a.startsWith("--tty-test")) || ""
        running: arg !== "" && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("accessibility") }
            else if (step === 1) { console.warn("TTY before", JSON.stringify(needSettings().ttyForTest()), "cards", JSON.stringify(needSettings().cardsForTest())); shot("tty-before") }
            else if (step === 2) { if (arg.endsWith("=on")) needSettings().toggleTtyForTest(true); else if (arg.endsWith("=off")) needSettings().toggleTtyForTest(false) }
            else if (step === 3) { console.warn("TTY after", JSON.stringify(needSettings().ttyForTest()), "cards", JSON.stringify(needSettings().cardsForTest())); shot("tty-after") }
            else { Qt.quit(); return }
            step++
        }
    }
    ]
}
