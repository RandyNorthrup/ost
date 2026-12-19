// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --join-chat-bubble --join-watch-reaction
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

    // --join-chat-bubble: log a meeting chat bubble and capture the call
    // window with it; --join-watch-reaction: capture the first reaction
    // from someone else.
    Connections {
        target: chatBackend
        enabled: Qt.application.arguments.indexOf("--join-chat-bubble") >= 0 || Qt.application.arguments.indexOf("--join-watch-reaction") >= 0
        function onChatBubble(mri, name, text) {
            if (Qt.application.arguments.indexOf("--join-chat-bubble") < 0) return
            console.warn("JOIN chat bubble", name, text)
            bubbleShot.restart()
        }
    },

    Connections {
        target: callBackend
        enabled: Qt.application.arguments.indexOf("--join-chat-bubble") >= 0 || Qt.application.arguments.indexOf("--join-watch-reaction") >= 0
        function onMeetingReaction(mri, name) {
            if (Qt.application.arguments.indexOf("--join-watch-reaction") >= 0 && mri.toLowerCase() !== backend.userMri.toLowerCase())
                reactionShot.restart()
        }
    }
    ]
}
