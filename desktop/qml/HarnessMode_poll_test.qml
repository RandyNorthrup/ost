// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --poll-test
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

    // --poll-test: in the test group chat, the newest Polls card (OST TEST 126):
    // its refresh (for its author), the sender line, a capture; with
    // --poll-vote=<choice> it votes ("0" Red, "1" Blue) and captures Teams'
    // response bar and, once the bot edits its results, the results.
    // Logs POLL lines.
    Timer {
        running: Qt.application.arguments.indexOf("--poll-test") >= 0 && backend.signedIn && harness.testGroupChat() !== null
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property var poll: null
        onTriggered: {
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (...a) => console.warn("POLL", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const voteArg = Qt.application.arguments.find(a => a.startsWith("--poll-vote="))
            const card = m => (m.cards || []).findIndex(c => c.content && (c.content.actions || []).some(a => a.title === "Submit Vote"))
            if (step === 0) { const c = harness.testGroupChat(); if (!c) { harness.stopNoTestChat(); return } chatBackend.selectChat(c.id, c.name) }
            else if (step === 2) {
                const m = conversation.messages.filter(m => card(m) >= 0).pop()
                if (!m) { if (waited++ < 10) return; log("no poll"); Qt.quit(); return }
                poll = m; waited = 0
                conversation.jumpToNewest()
                log("poll", { id: m.id, sender: m.sender, via: m.on_behalf_of, bot: m.sender_mri, index: card(m) })
            } else if (step === 5) {
                log("state", conversation.cardStateForTest(poll.id)); cap("poll")
            } else if (step === 6) { if (!voteArg) { Qt.quit(); return } log("vote", conversation.cardActionForTest(poll.id, card(poll), "Submit Vote", { choice: voteArg.split("=")[1] })) }
            else if (step === 7) { log("busy", conversation.cardStateForTest(poll.id)); cap("busy") }
            else if (step === 9) { log("after", conversation.cardStateForTest(poll.id)); cap("voted") }
            else if (step === 14) {
                const results = conversation.messages.filter(m => (m.cards || []).some(c => JSON.stringify(c.content || {}).indexOf("responses") >= 0 || JSON.stringify(c.content || {}).indexOf("response\"") >= 0)).pop()
                log("results", results ? { id: results.id, edited: results.edited, text: JSON.stringify(results.cards[0].content).match(/\d+ responses?/) } : null)
                cap("results")
            }
            else if (step === 15) Qt.quit()
            step++
        }
    }
    ]
}
