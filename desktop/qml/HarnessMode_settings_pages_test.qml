// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --settings-pages-test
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

    // --settings-pages-test --shots=<dir>: every Settings page (st-<page>, and
    // st-<page>-2 scrolled down) and General ▸ Out of office (st-oof);
    // logs what the synced settings read. Changes nothing; quit.
    Timer {
        running: Qt.application.arguments.indexOf("--settings-pages-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        // (A personal account's own pages, Teams free's.)
        readonly property var pages: running ? needSettings().pages.map(p => p.key).concat(["about"]) : []
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) rail.current = "settings"
            const i = Math.floor((step - 1) / 3), k = (step - 1) % 3
            if (step >= 1 && i < pages.length) {
                if (k === 0) needSettings().pageForTest(pages[i])
                else if (k === 1) {
                    shot("st-" + pages[i])
                    // Devices: then its camera list, open, and logged.
                    if (pages[i] === "devices") { console.warn("ST cameras", callBackend.videoDevices()); needSettings().openCameraListForTest() }
                } else if (pages[i] === "devices") shot("st-devices-cameras")
                else { needSettings().scrollForTest(); shot("st-" + pages[i] + "-2") }
            } else if (step === 1 + pages.length * 3) { console.warn("ST settings", settingsBackend.settingsJson.slice(0, 1500)); needSettings().pageForTest("general", "oof") }
            else if (step === 2 + pages.length * 3) shot("st-oof")
            else if (step === 3 + pages.length * 3) Qt.quit()
            step++
        }
    }
    ]
}
