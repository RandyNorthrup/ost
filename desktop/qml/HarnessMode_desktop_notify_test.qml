// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --desktop-notify-test --notify-watch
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

    // --desktop-notify-test (signed out is enough): OST's test notification
    // through its own path (the desktop's notification where OST draws no
    // banner: GNOME Wayland, WSLg's Weston, OST_SYSTEM_NOTIFICATIONS=1), for
    // a notification server that records it (tools/testinfra notifycap).
    // DESKNOTIFY lines: ready (banner support, platform), sent, and the main
    // window's state for 20 s after, then done.
    // --notify-watch=<seconds>: nothing done here (no chat opened, nothing
    // sent, no call: it only watches); a NOTIFYWATCH line on every
    // change of where OST is (window active and shown, app bar view, chat,
    // call state, the pre-join window) for that long, for notifications
    // clicked from outside.
    Timer {
        readonly property bool notifyTest: Qt.application.arguments.indexOf("--desktop-notify-test") >= 0
        readonly property int watchFor: parseInt((Qt.application.arguments.find(a => a.startsWith("--notify-watch=")) || "--notify-watch=0").slice(15)) || 0
        running: notifyTest || (Qt.application.arguments.some(a => a.startsWith("--notify-watch=")) && watchFor > 0)
        interval: 500; repeat: true
        property int step: 0
        property string last: ""
        onTriggered: {
            const st = step++
            const tag = notifyTest ? "DESKNOTIFY" : "NOTIFYWATCH"
            const log = (...a) => console.warn(tag, ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const where = "active " + window.active + " visible " + window.visible + " view " + rail.current
                + " chat " + JSON.stringify(chatBackend.currentChatName || "") + " call " + (callBackend.callState || "none")
                + " prejoin " + (!!window.preJoin && window.preJoin.visible)
            if (st === 0) { log("ready", "banner support", backend.bannerSupport(), "platform", Qt.platform.pluginName, "signed in", backend.signedIn, where); last = where; return }
            if (notifyTest && st === 4) { settingsBackend.testNotification(); log("sent"); return }
            if (where !== last) { last = where; log((st / 2).toFixed(1) + "s", where) }
            if (st >= 2 * (notifyTest ? 24 : watchFor)) { log("done"); Qt.quit() }
        }
    }
    ]
}
