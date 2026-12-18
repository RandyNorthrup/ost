// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --app-window-test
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

    // --app-window-test=<key>: that hosted app (planner, onenote,
    // whiteboard, shifts, clipchamp) from the app bar, then its window of
    // its own (Open in new window); after 30 s APPWINDOW lines: the window's
    // size and title, the page's host events, header and context, and the
    // rail menu's items; app-window.png (the window). Quits unless
    // --app-window-stay.
    Timer {
        readonly property string key: (Qt.application.arguments.find(a => a.startsWith("--app-window-test=")) || "").slice(18)
        running: key.length > 0 && backend.signedIn && chatList.chats.length > 1
        interval: 3000; repeat: true
        property int step: 0
        property var w: null
        onTriggered: {
            if (step === 0) rail.openApp(key)
            else if (step === 3) w = window.popOutApp(key)
            else if (step === 13 && w) {
                const v = w.pageForTest()
                console.warn("APPWINDOW", JSON.stringify({ title: w.title, size: [w.width, w.height], events: v.hostEvents, header: v.headerShown, tab: v.personalTab ? v.personalTab.entity_id : "" }))
                w.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-app-window.png")))
            }
            else if (step === 15) { if (Qt.application.arguments.indexOf("--app-window-stay") < 0) Qt.quit() }
            step++
        }
    }
    ]
}
