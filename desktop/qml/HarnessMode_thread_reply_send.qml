// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --thread-reply-send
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
    id: self
    /// The window's theme, typed: read it as self.th.<token> (TASK-0666).
    readonly property Theme th: theme
    property list<QtObject> timers: [

    // --thread-reply-send=<channel id>~<post id>~<text> (test setup for
    // TASK-0409's side-by-side check, from another test account): replies
    // to a channel post with the text (~ in it read as spaces after the
    // first two), logs THREADREPLY and quits once the reply is in.
    Timer {
        readonly property var arg: (Qt.application.arguments.find(a => a.startsWith("--thread-reply-send=")) || "").slice(20).split("~")
        running: arg.length >= 3 && backend.signedIn
        interval: 3000; repeat: true
        property int step: 0
        onTriggered: {
            const channel = arg[0], root = arg[1], text = arg.slice(2).join(" ")
            if (step === 0) chatBackend.openThreadWindow(channel, root)
            else if (step === 1) chatBackend.sendThreadReply(channel, root, "<p>" + self.th.esc(text) + "</p>", "[]", "", false)
            else {
                const all = chatBackend.threadWindowsJson ? JSON.parse(chatBackend.threadWindowsJson) : {}
                const mine = (all[channel + ";messageid=" + root] || []).filter(m => m.mine && (m.text || "").indexOf(text) >= 0)
                console.warn("THREADREPLY", mine.length ? mine[mine.length - 1].id : "pending", step)
                if ((mine.length && /^[0-9]+$/.test(String(mine[mine.length - 1].id))) || step > 12) Qt.quit()
            }
            step++
        }
    }
    ]
}
