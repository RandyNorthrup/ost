// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-keys-test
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

    // --chatlist-keys-test: the chat list's Up / Down (Teams opens each
    // chat as you arrive), then with "Use Enter or Spacebar to show
    // content" on (synced, put back after) Down only moves and Enter opens.
    // Logs CLKEYS lines.
    Timer {
        running: Qt.application.arguments.indexOf("--chatlist-keys-test") >= 0 && backend.signedIn && chatList.chats.length > 2 && settingsBackend.settingsJson.length > 0
        interval: 2000; repeat: true
        property int step: 0
        property bool before: false
        onTriggered: {
            const log = (...a) => console.warn("CLKEYS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const key = k => { chatList.forceActiveFocus(); if (k === "down") chatList.moveFocus(1); else if (k === "enter") chatList.openFocused() }
            switch (step) {
            case 0: before = chatList.enterToOpen; rail.current = "chat"; { const c = chatList.navItems.find(x => x.kind === "chat"); chatBackend.selectChat(c.id, c.label) } break
            case 1: log("start", chatBackend.currentChatName, "enterToOpen", chatList.enterToOpen); key("down"); break
            case 2: log("down opens", chatBackend.currentChatName, chatList.focusId === chatBackend.currentChatId); window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-auto.png"))); needSettings().setPropForTest("userPersonalSettings", "messagingSettings.disableAutomaticConvSwitchOnKeyboardNav", true); break
            case 4: log("enterToOpen", chatList.enterToOpen); key("down"); break
            case 5: log("down only moves", chatBackend.currentChatName, "focus", chatList.focusId === chatBackend.currentChatId); window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-moved.png"))); key("enter"); break
            case 6: log("enter opens", chatBackend.currentChatName, chatList.focusId === chatBackend.currentChatId); needSettings().setPropForTest("userPersonalSettings", "messagingSettings.disableAutomaticConvSwitchOnKeyboardNav", before); break
            case 8: log("back", chatList.enterToOpen); Qt.quit(); return
            }
            step++
        }
    }
    ]
}
