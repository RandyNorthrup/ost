// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agent-welcome-test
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

    // --agent-welcome-test --open-chat=<channel id>: a Channel Agent's
    // welcome as Teams draws it (AGENTWELCOME lines: the sender, its app,
    // the suggested actions and feedback; agent-welcome.png), then its
    // "@agent" picked as a click would (the thread opens with the mention in
    // its reply box; agent-welcome-picked.png); the box is cleared again
    // and nothing is sent.
    Timer {
        running: Qt.application.arguments.indexOf("--agent-welcome-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        onTriggered: {
            const log = (...a) => console.warn("AGENTWELCOME", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const id = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const cap = tag => window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")); log("shot", tag) })
            if (step === 0) {
                const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                const ch = teams.reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (!ch) return
                log("channel", ch.name); chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 3) {
                const st = conversation.suggestionsForTest(false)
                if (!st.found && waits++ < 10) return
                log("welcome", st, "layout", conversation.channelLayout, "events", (conversation.messages || []).filter(m => m.event).map(m => m.event.kind + ": " + m.text))
            } else if (step === 5) cap("agent-welcome")
            else if (step === 6) log("picked", conversation.suggestionsForTest(true))
            else if (step === 8) {
                if (conversation.postsLayout) log("post reply", conversation.postReplyForTest())
                else { const t = threadsPane.threadForTest(); log("thread", threadsPane.rootId, "reply box", t ? t.composeTextForTest() : "") }
            }
            else if (step === 9) {
                cap("agent-welcome-picked")
                // --agent-ask=<text> (`~` for spaces): the question goes after
                // the mention and is sent; the agent's answers are then
                // followed for up to five minutes (AGENTWELCOME answer).
                const ask = (Qt.application.arguments.find(a => a.startsWith("--agent-ask=")) || "").slice(12).replace(/~/g, " ")
                if (ask) {
                    if (conversation.postsLayout) conversation.postAskForTest(ask)
                    else { const t = threadsPane.threadForTest(); t.composeForTest().insertText(ask); t.sendForTest() }
                    log("asked", ask)
                    asked = Date.now()
                    return void (step = 40)
                }
            }
            else if (step >= 40 && step < 200) {
                // The newest agent message after the question, once it stops changing.
                const th = conversation.postsLayout ? null : threadsPane.threadForTest()
                const all = (conversation.messages || []).concat(th ? (th.messages || []) : [])
                const ans = all.filter(m => String(m.sender_mri || "").indexOf("28:") === 0 && (parseInt(m.id) || 0) > asked - 120000).pop()
                const key = ans ? ans.id + ":" + (ans.html || "").length + ":" + JSON.stringify(ans.suggested || []).length : ""
                if (ans && key === lastKey && ++same >= 4) {
                    log("answer", { id: ans.id, html: String(ans.html || "").slice(0, 3000), suggested: ans.suggested || [], cards: (ans.cards || []).map(c => c.content_type) })
                    cap("agent-answer"); return void (step = 200)
                }
                if (key !== lastKey) same = 0
                lastKey = key
                if (Date.now() - asked > 300000) { log("no answer"); Qt.quit(); return }
            }
            else if (step === 201) Qt.quit()
            else if (step === 10 && conversation.postsLayout) { conversation.clearPostReplyForTest(); log("cleared post reply", conversation.postReplyForTest()) }
            else if (step === 10) { const t = threadsPane.threadForTest(); if (t) t.composeForTest().clearForTest(); log("cleared", t ? t.composeTextForTest() : "") }
            else if (step === 11) Qt.quit()
            step++
        }
        property int waits: 0
        property real asked: 0
        property string lastKey: ""
        property int same: 0
    }
    ]
}
