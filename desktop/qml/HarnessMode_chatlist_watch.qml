// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --chatlist-watch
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

    // --chatlist-watch: every 2 s a CHATWATCH line with the rows the chat
    // list shows and how many of its chats are hidden or unread (live
    // checks of hides and unhides from other clients).
    Timer {
        running: Qt.application.arguments.indexOf("--chatlist-watch") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        onTriggered: console.warn("CHATWATCH", new Date().toISOString(), "rows", Object.keys(chatList.rowsForTest).length,
                                  "chats", chatList.chats.length, "shown", chatList.chats.filter(c => chatList.chatShown(c)).length,
                                  "hidden", chatList.chats.filter(c => c.hidden).length, "unread", chatList.chats.filter(c => c.unread).length)
    }
    ]
}
