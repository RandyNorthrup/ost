// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --manage-channel-test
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

    // --manage-channel-test with --open-chat=<channel id> --shots=<dir>
    // [--manage-moderation=0|1|2]: open Manage channel (mc-settings.png, the
    // General setting logged), optionally pick a moderation choice and log
    // what it reads back, then Analytics (mc-analytics.png, the data
    // logged), the More options menu (mc-menu.png) and quit.
    Timer {
        running: Qt.application.arguments.indexOf("--manage-channel-test") >= 0 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const pick = (Qt.application.arguments.find(a => a.startsWith("--manage-moderation=")) || "").slice(20)
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            if (step === 0) { window.openManageChannel(id); if (!window.manage) return }
            else if (step === 2) { console.warn("MANAGE general", needManageChannel().generalSetting); shot("mc-settings") }
            else if (step === 3 && pick !== "") chatBackend.channelAction("moderation", window.manage.teamId, id, pick)
            else if (step === 6 && pick !== "") { needManageChannel().loadModeration() }
            else if (step === 8) { console.warn("MANAGE general now", needManageChannel().generalSetting); needManageChannel().tab = "analytics" }
            else if (step === 11) { const a = needManageChannel().analyticsForTest(); console.warn("MANAGE analytics", a.failed, JSON.stringify(a.result)); shot("mc-analytics") }
            else if (step === 12) { const m = needManageChannel().menuForTest(); m.show(manageChannel, needManageChannel().width - 7 - m.menu.implicitWidth, 42.2) }
            else if (step === 13) shot("mc-menu")
            else if (step === 14) Qt.quit()
            step++
        }
    }
    ]
}
