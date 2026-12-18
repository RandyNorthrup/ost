// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --new-chat-window-test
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

    // --new-chat-window-test: Settings ▸ General ▸ Starting chats on New
    // window (synced), Ctrl+N's window captured with a person picked (never
    // sent), then the window closed and the setting put back. Logs NEWWIN
    // lines.
    Timer {
        running: Qt.application.arguments.indexOf("--new-chat-window-test") >= 0 && backend.signedIn && settingsBackend.settingsJson.length > 0
        interval: 2500; repeat: true
        property int step: 0
        property bool before: false
        onTriggered: {
            const log = (...a) => console.warn("NEWWIN", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0: before = window.newChatInWindow; rail.current = "settings"; needSettings().pageForTest("general"); break
            case 2: needSettings().setPropForTest("userPersonalSettings", "messagingSettings.alwaysPopOutNewChat", true); break
            case 4: window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-setting.png"))); log("in window", window.newChatInWindow, typeof window.syncedProps.userPersonalSettings, JSON.stringify((window.syncedProps.userPersonalSettings || {}).messagingSettings || null).slice(0, 300)); window.startNewChat(); break
            case 5: chatBackend.searchPeople("OST Test 2"); break
            case 7: log("window", !!window.newChatWin); if (window.newChatWin) window.newChatWin.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-window.png"))); break
            case 8: if (window.newChatWin) window.newChatWin.close(); needSettings().setPropForTest("userPersonalSettings", "messagingSettings.alwaysPopOutNewChat", before); break
            case 11: log("back", window.newChatInWindow); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
