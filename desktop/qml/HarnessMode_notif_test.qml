// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --notif-test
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

    // --notif-test: Settings ▸ Notifications and activity's Posts in all
    // shown channels, meeting chat, Calendar and Presence rows; the Calendar
    // invites choice changed and put back; Manage status notifications.
    // Logs NOTIF lines.
    Timer {
        running: Qt.application.arguments.indexOf("--notif-test") >= 0 && backend.signedIn && settingsBackend.settingsJson.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const log = (...a) => console.warn("NOTIF", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const props = () => JSON.parse(settingsBackend.settingsJson).props || {}
            const cal = () => { var g = props().userGraphSettings || {}; var a = g["ef56c0de-36fc-4ef8-b417-3d82ba9d073c"] || {}; return [(a.toastSettings || {}).privateMeetingCreated, (a.activityGenerationSettings || {}).privateMeetingCreated] }
            switch (step) {
            case 0: rail.current = "settings"; needSettings().pageForTest("notifications"); break
            case 1: { const u = props().userPersonalSettings || {}; log("chat", u.chatSettings, "posts", (u.activityGenerationSettings || {}).Visible_ChannelNewMessage_v2, "calendar", cal()); needSettings().scrollForTest(); break }
            case 2: cap("bottom"); settingsBackend.changeSetting("prop", "userGraphSettings", JSON.stringify({ "ef56c0de-36fc-4ef8-b417-3d82ba9d073c": { toastSettings: { privateMeetingCreated: true } } })); break
            case 4: settingsBackend.loadSettings(); break
            case 6: log("calendar after", cal()); settingsBackend.changeSetting("prop", "userGraphSettings", JSON.stringify({ "ef56c0de-36fc-4ef8-b417-3d82ba9d073c": { toastSettings: { privateMeetingCreated: false } } })); break
            case 8: settingsBackend.loadSettings(); needSettings().pageForTest("notifications", "status"); break
            case 10: log("calendar restored", cal()); cap("status"); break
            case 11: Qt.quit(); return
            }
            step++
        }
    }
    ]
}
