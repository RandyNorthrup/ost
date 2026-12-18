// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --collab-test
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

    // --collab-test: Settings ▸ Chats and channels' "Viewing chats, teams,
    // and channels", then Separate: Chat's list, the Teams app's, a channel
    // opened from it; back to Combined. Logs COLLAB lines.
    Timer {
        running: Qt.application.arguments.indexOf("--collab-test") >= 0 && backend.signedIn && chatList.chats.length > 2
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const log = (...a) => console.warn("COLLAB", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const set = unified => settingsBackend.changeSetting("prop", "simpleCollabUserSettings", JSON.stringify({ hasUserEnabledAdaptiveRailForDesktop: true, hasUserEnabledUnifiedAppForDesktop: unified }))
            switch (step) {
            case 0: rail.current = "settings"; needSettings().pageForTest("chats"); break
            case 1: cap("settings"); set(false); break
            case 3: log("split", window.splitView); window.openCollab("chats"); break
            case 4: log("chat pane", chatList.pane, chatList.pillDefs.map(p => p.label), chatList.sections.map(s => s.folder.kind)); cap("chats"); break
            case 5: window.openCollab("teams"); break
            case 6: log("teams pane", chatList.pane, chatList.pillDefs.map(p => p.label), chatList.sections.map(s => s.folder.kind)); cap("teams"); break
            case 7: { const t = (chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []).find(t => (t.channels || []).length); const ch = t.channels[0]; window.openCollab("chats"); chatBackend.selectChat(ch.id, ch.name); break }
            case 9: log("after channel", window.collabPane); cap("channel"); break
            case 10: set(true); break
            case 12: log("restored split", window.splitView, chatList.pane); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
