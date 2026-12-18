// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --owners-bots-mention-test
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

    // --owners-bots-mention-test --shots=<dir> (TASK-0422). In OST Test
    // Team's "OST test channel" compose: the @ picker's rows for Teams'
    // queries (MENTION lines with the picker's width and the rows' heights;
    // pictures at-<query>), then picks Forms ("@forms") and Team Owners
    // ("@own") and logs what the editor holds (PICKED lines; pictures
    // picked-*). Sends nothing.
    Timer {
        running: Qt.application.arguments.indexOf("--owners-bots-mention-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 2500; repeat: true
        property int step: 0
        readonly property var queries: ["team", "own", "forms", "micro", "t", "s", "OST", "tag", "surv", "polls"]
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + n + ".png"))
            const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
            const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
            if (!ch) { console.warn("MENTION no channel"); Qt.quit(); return }
            if (step === 0) { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name); step++; return }
            if (step === 1) { conversation.posting = true; step = 10; return }
            const c = conversation.composeForTest()
            const pickRow = q => { c.clearForTest(); c.focusEditor(); c.mentionForTest("@" + q) }
            // Each query: typed, given a step for the bots to come, then
            // its rows and a picture.
            const n = queries.length * 3
            if (step >= 10 && step < 10 + n) {
                const i = Math.floor((step - 10) / 3), phase = (step - 10) % 3
                if (phase === 0) { c.clearForTest(); c.focusEditor(); c.mentionForTest("@" + queries[i]) }
                else if (phase === 2) {
                    const p = c.mentionPickerForTest()
                    console.warn("MENTION", JSON.stringify("@" + queries[i]), "width", p.width, JSON.stringify(c.mentionRowsForTest()))
                    if (i === 0) console.warn("MENTION bots", JSON.stringify(c.teamBots))
                    shot("at-" + queries[i])
                }
                step++; return
            }
            // Pick Forms, then Team Owners.
            const picks = [["forms", "bot: "], ["own", "tag: Team Owners"]]
            const j = step - 10 - n
            if (j < picks.length * 3) {
                const [q, starts] = picks[Math.floor(j / 3)], phase = j % 3
                if (phase === 0) pickRow(q)
                else if (phase === 1) {
                    const idx = c.mentionRowsForTest().findIndex(r => r.indexOf(starts) === 0)
                    console.warn("PICKED row", q, idx)
                    if (idx >= 0) c.pickMentionForTest(idx)
                } else {
                    console.warn("PICKED", q, c.formattedText().replace(/\n/g, " ").slice(-700))
                    shot("picked-" + q)
                }
                step++; return
            }
            c.clearForTest(); conversation.posting = false
            console.warn("MENTION done"); Qt.quit()
        }
    }
    ]
}
