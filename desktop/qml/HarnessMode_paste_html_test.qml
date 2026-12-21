// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --paste-html-test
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

    // --paste-html-test: Ctrl+V into the first chat's compose box with HTML
    // another app put on the clipboard (TASK-0568: src/netguard.cpp
    // sanitizes it); PASTEHTML logs what the box holds, then it is cleared
    // (nothing is sent).
    Timer {
        running: Qt.application.arguments.indexOf("--paste-html-test") >= 0 && backend.signedIn && chatList.chats.length > 0
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const c = conversation.composeForTest()
            switch (step++) {
            case 0: { const ch = chatList.chats[0]; rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name); break }
            case 2: conversation.focusCompose(); linkTyper.typeText("\u0016"); break
            case 3: console.warn("PASTEHTML", JSON.stringify(c.formattedText())); break
            case 4: c.clear(); Qt.quit(); break
            }
        }
    }
    ]
}
