// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --new-chat-form-test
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

    // --new-chat-form-test with --shots=<dir>: Teams' new chat form before
    // picking anyone (the suggestions and the note), after picking the
    // first suggestion you have a chat with (its messages under the To
    // row), with the group name open, and with two people (the note). It
    // never sends: the form is closed at the end (NEWCHAT lines).
    Timer {
        running: Qt.application.arguments.indexOf("--new-chat-form-test") >= 0 && backend.signedIn
        interval: 2000; repeat: true
        property int step: 0
        onTriggered: {
            const st = step++
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp/act").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "newchat-" + n + ".png"))
            const r2 = v => Math.round(v * 100) / 100
            if (st === 0) { rail.current = "chat"; window.composing = true }
            else if (st === 2) {
                const p = needNewChat().mapToItem(null, 0, 0)
                console.warn("NEWCHAT empty at", r2(p.x), r2(p.y), r2(needNewChat().width), r2(needNewChat().height), "suggesting", needNewChat().suggesting,
                    "history", needNewChat().history, "compose y", r2(needNewChat().composeBox().y), r2(needNewChat().composeBox().height))
                // Teams' rows: name | second line [| Guest].
                console.warn("NEWCHAT suggestions", JSON.stringify(needNewChat().suggestions.map(x => x.name + " | " + (x.sub || "") + (x.guest ? " | Guest" : ""))))
                shot("empty")
            }
            else if (st === 3) {
                const s1 = needNewChat().suggestions.find(x => needNewChat().chatWith(x.id)) || needNewChat().suggestions[0]
                if (s1) needNewChat().pick(s1)
            }
            else if (st === 5) {
                console.warn("NEWCHAT picked", JSON.stringify(needNewChat().picked), "history", needNewChat().history, needNewChat().existingChat, "current", chatBackend.currentChatId)
                shot("picked")
            }
            else if (st === 6) { needNewChat().naming = true }
            else if (st === 7) shot("group")
            else if (st === 8) {
                needNewChat().naming = false
                const s2 = needNewChat().suggestions.find(x => !x.you) || needNewChat().suggestions[0]
                if (s2) needNewChat().pick(s2)
            }
            else if (st === 9) { console.warn("NEWCHAT two", JSON.stringify(needNewChat().picked.map(x => x.name)), "history", needNewChat().history); shot("two") }
            else if (st === 10) { window.composing = false; console.warn("NEWCHAT closed", window.composing) }
            else if (st === 11) Qt.quit()
        }
    }
    ]
}
