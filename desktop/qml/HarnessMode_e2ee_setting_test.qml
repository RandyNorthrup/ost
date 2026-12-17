// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --e2ee-setting-test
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

    // --e2ee-setting-test[=on|off]: Settings ▸ Privacy's End-to-end
    // encrypted calls card: logs E2EE lines (your choice and whether the
    // tenant allows it) and captures it (`-e2ee-card.png`); `=on` / `=off`
    // saves that choice (where Teams keeps it), reloads the settings and
    // logs what the service now holds (`-e2ee-card-saved.png`).
    Timer {
        readonly property string arg: (Qt.application.arguments.find(a => a.startsWith("--e2ee-setting-test")) || "")
        running: arg.length > 0 && backend.signedIn && backend.orgName.length > 0
        interval: 3000; repeat: true
        property int step: 0
        readonly property string want: arg.indexOf("=") > 0 ? arg.split("=")[1] : ""
        function shot(n) { window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + n + ".png"))) }
        function state() { const mt = needSettings().mt; return "on " + (mt.useEndToEndEncryption === true) + " allowed " + (mt.e2eeAllowedByAdmin === true) }
        onTriggered: {
            if (step === 0) { rail.current = "settings"; needSettings().pageForTest("privacy") }
            else if (step === 1) needSettings().scrollForTest()
            else if (step === 2) { console.warn("E2EE card", state()); shot("e2ee-card") }
            else if (step === 3) { if (want === "on" || want === "off") settingsBackend.changeSetting("mt", "useEndToEndEncryption", JSON.stringify(want === "on")); else { Qt.quit(); return } }
            else if (step === 5) settingsBackend.loadSettings()
            else if (step === 7) { console.warn("E2EE saved", state(), "wanted", want); shot("e2ee-card-saved") }
            else if (step > 7) { Qt.quit(); return }
            step++
        }
    }
    ]
}
