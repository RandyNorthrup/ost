// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --word-mention-test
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

    // --word-mention-test --shots=<dir> (TASK-0428, TASK-0429, TASK-0430,
    // TASK-0435). In OST Test Team's "OST test channel" compose: the @
    // picker's rows for "@OST" and "@t" (ORDER lines; pictures order-*),
    // then picks OST Test Team, OST test channel 2, OST test tag, General
    // and a person (--word-person=<name>, default OST Test 1) into "OST
    // TEST 428 OST per-word <time>" and logs the editor's links (WORDS line; picture
    // words). With --post it posts that, logs the post's HTML, mentions and
    // edit form (POSTED lines), keeps it --keep=<seconds> (default 60) for
    // a look in Teams, then deletes it (DELETED). Deletes only its own post.
    Timer {
        running: Qt.application.arguments.indexOf("--word-mention-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        property int waited: 0
        property string postId: ""
        readonly property string runTag: Qt.formatTime(new Date(), "hhmmss")
        readonly property int keep: parseInt((Qt.application.arguments.find(a => a.startsWith("--keep=")) || "--keep=60").slice(7), 10) || 60
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
            if (!ch) { console.warn("WORDS no channel"); Qt.quit(); return }
            if (step > 200) { console.warn("WORDS timed out"); Qt.quit(); return }
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name); step++; return }
            if (step === 1) { conversation.posting = true; step = 10; return }
            const c = conversation.composeForTest()
            const text = "OST TEST 428 OST per-word " + runTag
            // The channels' order for "@OST" and "@t".
            const orderQs = ["OST", "t"]
            if (step >= 10 && step < 10 + orderQs.length * 2) {
                const i = Math.floor((step - 10) / 2)
                if ((step - 10) % 2 === 0) { c.clearForTest(); c.focusEditor(); c.mentionForTest("@" + orderQs[i]) }
                else { console.warn("ORDER", JSON.stringify("@" + orderQs[i]), JSON.stringify(c.mentionRowsForTest())); shot("order-" + orderQs[i]) }
                step++; return
            }
            // Each pick: its words before it, the query, then the row (the
            // channel's query has three spaces, as Teams takes it, TASK-0430;
            // the person goes out in Teams' read-only wrapper, TASK-0435).
            const person = (Qt.application.arguments.find(a => a.startsWith("--word-person=")) || "--word-person=OST Test 1").slice(14)
            const picks = [["Team ", "OST Test Team", "team: OST Test Team"], [" channel ", "OST test channel 2", "channel: OST test channel 2"],
                           [" tag ", "OST test tag", "tag: OST test tag"], [" general ", "General", "channel: General"],
                           [" person ", person, "person: " + person]]
            const base = 10 + orderQs.length * 2
            if (step === base) { c.clearForTest(); c.focusEditor(); c.mentionForTest(text + " "); step++; return }
            const j = step - base - 1
            if (j >= 0 && j < picks.length * 2) {
                const [before, q, row] = picks[Math.floor(j / 2)]
                if (j % 2 === 0) c.mentionForTest(before + "@" + q)
                else {
                    const idx = c.mentionRowsForTest().findIndex(r => r.indexOf(row) === 0)
                    console.warn("WORDS pick", JSON.stringify(row), idx)
                    if (idx >= 0) c.pickMentionForTest(idx)
                }
                step++; return
            }
            const after = base + 1 + picks.length * 2
            if (step === after) {
                c.mentionForTest(" end")
                const links = (c.formattedText().match(/<a href="[^"]*">(?:<span[^>]*>)?[^<]*/g) || []).map(a => a.replace(/<span[^>]*>/, ""))
                console.warn("WORDS", JSON.stringify(links))
                console.warn("WORDS html", c.formattedText().replace(/\n/g, " ").replace(/^.*<body[^>]*>/, "").slice(0, 3000))
                shot("words")
                if (Qt.application.arguments.indexOf("--post") < 0) { c.clearForTest(); conversation.posting = false; console.warn("WORDS done"); Qt.quit(); return }
                chatBackend.sendChannelPost(ch.id, c.formattedText(), "[]", "")
                c.clearForTest(); conversation.posting = false
                waited = 0; step++; return
            }
            if (step === after + 1) {
                const m = JSON.parse(chatBackend.messagesJson || "[]").filter(m => m.mine && (m.text || "").indexOf(text) >= 0 && /^[0-9]+$/.test(String(m.id)) && m.id !== m.client_message_id && !m.send_state).pop()
                if (!m) { if (waited++ > 12) { console.warn("POSTED none"); Qt.quit() } return }
                postId = m.id
                console.warn("POSTED", postId, JSON.stringify({ html: m.html, text: m.text, mention_kind: m.mention_kind, edit_html: m.edit_html }))
                waited = 0; step++; return
            }
            if (step === after + 2) {
                if (waited++ * 2.5 < keep) return
                chatBackend.deleteMessage(postId)
                console.warn("DELETED", postId)
                step++; return
            }
            if (step === after + 4) { console.warn("WORDS done"); Qt.quit() }
            step++
        }
    }
    ]
}
