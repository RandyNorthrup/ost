// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --calls-test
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

    // --calls-test: Settings ▸ Calls (captured top and lower), the greeting
    // language list and the custom greeting dialog (nothing saved).
    Timer {
        running: Qt.application.arguments.indexOf("--calls-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("calls") }
            else if (step === 1) shot("calls-top")
            else if (step === 2) needSettings().scrollToForTest(330)
            else if (step === 3) shot("calls-lower")
            else if (step === 4) needSettings().scrollForTest()
            else if (step === 5) shot("calls-bottom")
            else if (step === 6) { const d = needSettings().greetingDialogForTest(); d.oof = false; d.show("") }
            else if (step === 7) shot("greeting")
            else if (step === 8) { needSettings().greetingDialogForTest().close(); needSettings().pageForTest("accessibility") }
            else if (step === 9) { shot("accessibility"); }
            else if (step === 10) needSettings().pageForTest("about")
            else if (step === 11) { shot("about"); console.warn("CALLS notices", backend.thirdPartyNoticesUrl()) }
            else { Qt.quit(); return }
            step++
        }
    }
    ]
}
