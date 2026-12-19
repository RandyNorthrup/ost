// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --shortcut-profile-test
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

    // --shortcut-profile-test: Settings ▸ General's Keyboard shortcuts
    // card, the Teams + Slack profile picked (synced) and read back, then
    // Teams only again. Logs KBPROFILE lines.
    Timer {
        running: Qt.application.arguments.indexOf("--shortcut-profile-test") >= 0 && backend.signedIn && settingsBackend.settingsJson.length > 0
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const log = (...a) => console.warn("KBPROFILE", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            switch (step) {
            case 0: rail.current = "settings"; needSettings().pageForTest("general"); log("start", window.shortcutProfile); break
            case 1: needSettings().scrollForTest(); break
            case 2: window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-kb.png"))); needSettings().setPropForTest("keyboardShortcutsSettings", "shortcutProfile", "chats_alt"); break
            case 5: log("slack", window.shortcutProfile, window.slackShortcuts, window.zoomShortcuts); settingsBackend.loadSettings(); break
            case 7: log("reloaded", window.shortcutProfile); window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-kb-slack.png"))); needSettings().setPropForTest("keyboardShortcutsSettings", "shortcutProfile", "default"); break
            case 10: settingsBackend.loadSettings(); break
            case 12: log("back", window.shortcutProfile); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
