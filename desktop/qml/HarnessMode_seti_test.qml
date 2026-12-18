// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --seti-test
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

    // --seti-test --shots=<dir> (TASK-0088 AC3): the links into Settings,
    // each through the handler its button uses: Settings and more ▸
    // Settings, Ctrl+, (after another page), the DND banner's Change
    // settings, Pause notifications ▸ Notifications settings, Customize app
    // bar (with Teams' highlight, read at once and after it fades), the
    // compose hint, Customize view, a notification dialog's link, the
    // auto-follow card's link, the Editor card's two links, Schedule out of
    // office and a teams.microsoft.com/l/settings link. SETI lines;
    // pictures si-*.png.
    Timer {
        running: Qt.application.arguments.indexOf("--seti-test") >= 0 && backend.signedIn && !!chatBackend.teamsJson && settingsBackend.settingsJson.length > 0
        interval: 1500; repeat: true
        property int step: 0
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=.").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "si-" + n + ".png"))
            const log = tag => console.warn("SETI", tag, JSON.stringify({ rail: rail.current, page: needSettings().page, sub: needSettings().subPage, hl: needSettings().highlightForTest() }))
            switch (step) {
            case 0: rail.current = "chat"; break
            case 1: rail.current = "chat"; titleBar.openSettings(); break
            case 2: log("more-menu Settings"); needSettings().pageForTest("privacy"); break
            case 3: rail.current = "chat"; window.launchSettingsGeneral(); break
            case 4: log("Ctrl+, after Privacy"); break
            case 5: rail.current = "chat"; window.launchSettings("privacy_manage_priority_access"); break
            case 6: log("DND banner Change settings"); shot("dnd"); break
            case 7: rail.current = "chat"; titleBar.openNotificationSettings(); break
            case 8: log("Pause notifications > Notifications settings"); break
            case 9: rail.current = "chat"; chatList.customizeView(); break
            case 10: log("Customize view"); break
            case 11: rail.current = "chat"; conversation.openChatSettings(); break
            case 12: log("compose Enter hint"); shot("enter-hint"); break
            case 13: rail.current = "chat"; window.launchSettings("notifications"); break
            case 14: log("notification dialog link"); needSettings().launchSection("chats_and_channels"); break
            case 15: needSettings().followLinkForTest(); break
            case 16: log("auto-follow link"); shot("replies"); break
            case 17: rail.current = "chat"; window.showEditorSettings(true); break
            case 18: log("Editor Manage languages"); break
            case 19: rail.current = "chat"; window.showEditorSettings(false); break
            case 20: log("Editor settings"); shot("editor"); break
            case 21: rail.current = "chat"; titleBar.openOutOfOffice(); break
            case 22: log("Schedule out of office"); break
            case 23: rail.current = "chat"; conversation.openLink("https://teams.microsoft.com/l/settings/privacy"); break
            case 24: log("deep link /l/settings/privacy"); break
            case 25: rail.current = "chat"; rail.customizeRequested(); break
            case 26: log("Customize app bar (at once)"); shot("appbar"); break
            case 29: log("Customize app bar (4 s later)"); break
            case 30: Qt.quit(); break
            }
            step++
        }
    }
    ]
}
