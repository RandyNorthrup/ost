// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --surface-format-test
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

    // --surface-format-test (TASK-0860, signed out is enough): the surface
    // alpha bits each window committed. The main window asks for none (an
    // opaque window: 0); a banner, a see-through overlay, for 8. SURFACEFORMAT
    // lines: main, banner, done.
    Timer {
        running: Qt.application.arguments.indexOf("--surface-format-test") >= 0
        interval: 1000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const log = (...a) => console.warn("SURFACEFORMAT", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            if (st === 1) { log("platform", Qt.platform.pluginName, "main", window.title, "alpha", backend.windowAlphaBits(window.title)); banners.add({ id: "sf-1", kind: "standard", title: "OST Test", text: "Surface format check", chatId: "", messageId: "", senderMri: "", senderName: "OST Test", quickReply: false, seconds: 30, silent: true }) }
            else if (st === 3) { log("banner", banners.title, "alpha", backend.windowAlphaBits(banners.title), "visible", banners.visible); banners.dismiss("sf-1") }
            else if (st === 4) { log("done"); Qt.quit() }
        }
    }
    ]
}
