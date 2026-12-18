// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --tombstone-seed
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

    // --tombstone-seed (test setup for TASK-0410's side-by-side check, from
    // a test account): in OST Test Team > General, posts "OST TEST 410 …"
    // twice, replies to the second, then deletes both posts; logs SEED and
    // quits.
    Timer {
        running: Qt.application.arguments.indexOf("--tombstone-seed") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 3000; repeat: true
        property int step: 0
        property var a: null
        property var b: null
        onTriggered: {
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const ch = team ? team.channels.find(c => c.general) : null
            if (!ch) { console.warn("SEED no channel"); Qt.quit(); return }
            const p = t => "<p>" + t + "</p>"
            const mine = t => JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.mine && (m.text || "").indexOf(t) >= 0 && /^[0-9]+$/.test(String(m.id))).pop() || null
            if (step > 70) { console.warn("SEED timed out"); Qt.quit(); return }
            if (step === 0) chatBackend.selectChat(ch.id, ch.name)
            else if (step === 2) chatBackend.sendChannelPost(ch.id, p("OST TEST 410 post deleted with no replies"), "[]", "")
            else if (step === 3) chatBackend.sendChannelPost(ch.id, p("OST TEST 410 post deleted after a reply"), "[]", "")
            else if (step >= 4 && step < 30) {
                a = mine("OST TEST 410 post deleted with no replies"); b = mine("OST TEST 410 post deleted after a reply")
                console.warn("SEED posts", JSON.stringify([a && a.id, b && b.id]))
                if (a && b) { chatBackend.sendThreadReply(ch.id, b.id, p("OST TEST 410 reply under a deleted post"), "[]", "", false); step = 30 }
            } else if (step >= 31 && step < 50) {
                const r = mine("OST TEST 410 reply under a deleted post")
                console.warn("SEED reply", JSON.stringify(r && [r.id, r.root_id]))
                if (r) { chatBackend.deleteMessage(a.id); chatBackend.deleteMessage(b.id); step = 50 }
            } else if (step === 54) {
                const all = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.id === a.id || m.id === b.id)
                console.warn("SEED deleted", JSON.stringify(all.map(m => [m.id, !!m.deleted])))
                Qt.quit(); return
            }
            step++
        }
    }
    ]
}
