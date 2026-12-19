// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --attach-media-test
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

    // --attach-media-test: the cloud file picker's Media in OST group
    // test: the Timeline shown, clicked at a quarter, half and the end of
    // its channel (each goes to the pictures of that month), then
    // Waterfall at 300 px; the picker is closed and opened again (layout
    // and zoom kept, as Photos keeps them), and the saved setting is put
    // back. Logs ATTACHMEDIA lines; pictures attach-media-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--attach-media-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        property string before: ""
        onTriggered: {
            const p = conversation.cloudPickerForTest()
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("ATTACHMEDIA", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (step === 0) { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name); before = settingsBackend.setting("photosUxSetting") }
            else if (step === 2) { p.entry = "home"; p.open() }
            else if (step === 4) p.openForTest("media")
            else if (step === 7) { log("open", p.mediaForTest("show", true)); cap("timeline") }
            else if (step === 8) log("scrub 0.25", p.mediaForTest("scrub", 0.25))
            else if (step === 9) { cap("scrub-quarter"); log("scrub 0.5", p.mediaForTest("scrub", 0.5)) }
            else if (step === 10) { cap("scrub-half"); log("scrub 1", p.mediaForTest("scrub", 1)) }
            else if (step === 11) { cap("scrub-end"); p.mediaForTest("show", false); log("layout", p.mediaForTest("layout", "masonry")) }
            else if (step === 12) log("zoom", p.mediaForTest("zoom", 300))
            else if (step === 13) { cap("waterfall"); p.close() }
            else if (step === 14) { p.entry = "home"; p.open() }
            else if (step === 16) p.openForTest("media")
            else if (step === 19) { log("reopened", p.mediaForTest("")); cap("reopened"); p.close() }
            else if (step === 20) { settingsBackend.setSetting("photosUxSetting", before); log("restored", JSON.stringify(settingsBackend.setting("photosUxSetting"))); Qt.quit() }
            step++
        }
    }
    ]
}
