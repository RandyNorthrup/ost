// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --green-screen-test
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

    // --green-screen-test: Settings ▸ Devices' Video settings with the
    // camera on: Green Screen on (the detected colour, then a picked one),
    // with a background; then everything back. Logs GREEN lines.
    Timer {
        running: Qt.application.arguments.indexOf("--green-screen-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        property var before: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("GREEN", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const fx = videoEffects
            switch (step) {
            case 0: before = { gs: fx.greenScreen, c: fx.greenScreenColor, b: fx.background }; fx.setGreenScreen(false); fx.setGreenScreenColor(""); window.showGreenScreenSettings(); break
            case 3: cap("devices"); break
            case 4: fx.setBackground("blur"); fx.setGreenScreen(true); needSettings().pageForTest("devices"); break
            case 7: log("detected", fx.detectedColor); cap("green-detected"); break
            case 8: fx.setGreenScreenColor(backend.previewColorAt(0.05, 0.5)); log("picked", fx.greenScreenColor); break
            case 10: cap("green-picked"); break
            case 11: fx.setGreenScreen(before.gs); fx.setGreenScreenColor(before.c); fx.setBackground(before.b); rail.current = "chat"; break
            case 13: log("done"); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
