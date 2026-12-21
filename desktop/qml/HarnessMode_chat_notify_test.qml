// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chat-notify-test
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

    // --chat-notify-test=<group chat id> with --shots=<dir>: Teams' group
    // chat menu (Manage notifications in place of Mute), its flyout and
    // Customize's dialog (CHATNOTIFY lines, chat-notify-*.png); nothing is
    // saved unless --chat-notify-set=<all|mute> picks a preset (logged
    // after the reload), then quits.
    Timer {
        running: Qt.application.arguments.some(a => a.startsWith("--chat-notify-test=")) && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k + "=")) || "").slice(k.length + 1)
            const id = arg("--chat-notify-test"), set = arg("--chat-notify-set")
            const dir = (arg("--shots") || ".") + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "chat-notify-" + n + ".png"))
            const row = chatList.rowsForTest[id]
            if (!row) { if (step++ > 20) Qt.quit(); return }
            if (step === 1) { row.openMenu(row.width - 50, 30); console.warn("CHATNOTIFY menu", JSON.stringify(row.menuItemsForTest().map(i => i.label || "-"))) }
            else if (step === 2) shot("menu")
            else if (step === 3) { row.closeMenuForTest(); row.notifyFlyoutForTest() }
            else if (step === 5) shot("flyout")
            else if (step === 6) { row.closeMenuForTest(); row.notifyCustomizeForTest() }
            else if (step === 11) shot("customize")
            else if (step === 12 && set) chatBackend.channelAction("chat-notify", "", id, set)
            else if (step === 15) { chatBackend.channelAction("chat-notify-load", "", id, "") }
            else if (step === 17) { console.warn("CHATNOTIFY state", chatBackend.channelActionResult); Qt.quit() }
            step++
        }
    }
    ]
}
