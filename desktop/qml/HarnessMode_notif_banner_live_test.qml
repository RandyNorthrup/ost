// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --notif-banner-live-test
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

    // --notif-banner-live-test: the first real chat banner is answered from the
    // banner: BANNER-LIVE logs it, 4 s later it reacts with a heart and
    // sends a quick reply naming --notif-banner-live-test=<text>.
    Connections {
        target: backend
        enabled: Qt.application.arguments.some(a => a.startsWith("--notif-banner-live-test"))
        property bool done: false
        function onBannerRequested(json) {
            const t = JSON.parse(json)
            console.warn("BANNER-LIVE", json)
            if (done || t.kind !== "standard" || !t.quickReply) return
            done = true
            liveBannerTimer.chat = t.chatId
            liveBannerTimer.message = t.messageId
            liveBannerTimer.banner = t.id
            liveBannerTimer.start()
        }
    }
    ]
}
