// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --agent-answers-test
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

    // --agent-answers-test --open-chat=<channel id> --agent-thread=<root id>:
    // a Channel Agent's answers in that thread as Teams draws them (Loop
    // pages unfurled in place, plans, tasks, meetings and bot-mention
    // buttons): AGENTANSWERS each answer (its Loop links, commands and
    // actions), then each one opened past its see-more, `-answer-<n>.png`.
    Timer {
        running: Qt.application.arguments.indexOf("--agent-answers-test") >= 0 && backend.signedIn
        interval: 2500; repeat: true
        property int step: 0
        property var queue: []
        property int shot: 0
        onTriggered: {
            const log = (...a) => console.warn("AGENTANSWERS", ...a.map(x => typeof x === "string" ? x : JSON.stringify(x)))
            const arg = k => (Qt.application.arguments.find(a => a.startsWith(k)) || "").slice(k.length)
            const cap = tag => window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")); log("shot", tag) })
            if (step === 0) {
                const id = arg("--open-chat=")
                const teams = chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
                const ch = teams.reduce((a, t) => a.concat(t.channels), []).find(c => c.id === id)
                if (!ch) return
                chatBackend.selectChat(ch.id, ch.name)
            } else if (step === 3) conversation.openThread(arg("--agent-thread="))
            else if (step === 6) {
                const t = threadsPane.threadForTest()
                const answers = (t.messages || []).filter(m => String(m.sender_mri || "").indexOf("28:") === 0)
                for (const m of answers) {
                    const cmds = (m.suggested || []).filter(a => a.kind === "odsl").reduce((a, s) => a.concat((s.statements || []).map(st => st.command ? st.command.kind : st.name)), [])
                    log("answer", { id: m.id, text: String(m.text || "").slice(0, 60), loops: (m.flow || []).filter(p => !!p.loop_url).length, commands: cmds, actions: (m.suggested || []).filter(a => a.kind !== "odsl").map(a => a.title) })
                }
                queue = answers.filter(m => (m.flow || []).some(p => !!p.loop_url) || (m.suggested || []).some(a => (a.statements || []).some(s => !!s.command))).map(m => m.id)
                if (!queue.length && step < 30) return
            } else if (step >= 7) {
                const t = threadsPane.threadForTest()
                if (!queue.length) { Qt.quit(); return }
                const id = queue[0]
                if ((step - 7) % 3 === 0) { if (!(t.seeMoreOpen || {})[id]) t.seeMoreToggleForTest(id); else t.seeMoreShowForTest(id) }
                else if ((step - 7) % 3 === 2) { cap("answer-" + (++shot)); queue = queue.slice(1) }
            }
            step++
        }
    }
    ]
}
