// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --mention-edit-test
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

    // --mention-edit-test --shots=<dir> (TASK-0444, TASK-0445, TASK-0446).
    // In OST Test Team's "OST test channel" compose: Forms picked, "He"
    // and Help picked (CMDSPACE: the editor's text as code points and its
    // HTML); Forms picked, then real Backspaces with the menu's rows after
    // each (BOTBS lines), "H" typed and Help picked; the same after "x ";
    // then OST Test Team, OST test channel 2, OST test tag and a person
    // (--word-person=<name>, default OST Test 1) picked and taken back
    // with real Backspaces (MENTIONBS lines: the editor's links and text
    // after each). Sends nothing.
    Timer {
        running: Qt.application.arguments.indexOf("--mention-edit-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 1500; repeat: true
        property int step: 0
        property var plan: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "medit-" + n + ".png"))
            const c = () => conversation.composeForTest()
            const plain = () => c().plainText()
            const codes = () => Array.from(plain()).map(ch => ch.charCodeAt(0) < 0x80 && ch !== " " ? ch : "U+" + ch.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")).join("")
            const html = () => c().formattedText().replace(/\n/g, " ").replace(/^.*<body[^>]*>/, "").replace(/<\/body>.*$/, "")
            const links = () => (c().formattedText().match(/<a href="[^"]*">(?:<span[^>]*>)?[^<]*/g) || []).map(a => a.replace(/<span[^>]*>/, "").replace(/^<a href="([^"#]*)[^"]*">/, "$1 "))
            const rows = () => JSON.stringify(c().mentionRowsForTest())
            const at = q => () => { c().clearForTest(); c().focusEditor(); c().mentionForTest(q) }
            const pickRow = starts => () => {
                var i = c().mentionRowsForTest().findIndex(r => r.indexOf(starts) === 0)
                console.warn("MEDIT pick", JSON.stringify(starts), i)
                if (i >= 0) c().pickMentionForTest(i)
            }
            const key = t => () => { c().focusEditor(); draftTyper.typeText(t) }
            const bs = (tag, n) => {
                var out = []
                // (An argument, so each step logs its own count.)
                var after = k => () => console.warn(tag, "after bs", k + 1, "menu", rows(), "|", codes(), "|", JSON.stringify(links()))
                for (var i = 0; i < n; i++) out.push(key("\u0008"), after(i))
                return out
            }
            if (!plan) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
                if (!ch) { console.warn("MEDIT no channel"); Qt.quit(); return }
                const person = (Qt.application.arguments.find(a => a.startsWith("--word-person=")) || "--word-person=OST Test 1").slice(14)
                const p = [
                    () => { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) },
                    () => { conversation.posting = true },
                    () => {},
                    // TASK-0444: the command after a plain space.
                    at("@forms"), () => {}, pickRow("bot: Forms"), key("He"),
                    () => console.warn("CMDSPACE menu", rows()),
                    pickRow("command: Help"),
                    () => { console.warn("CMDSPACE text", codes()); console.warn("CMDSPACE html", html()); shot("cmdspace") },
                    at("@forms"), () => {}, pickRow("bot: Forms"), pickRow("command: Your question"),
                    () => { console.warn("CMDSPACE first", codes()); console.warn("CMDSPACE first html", html()) },
                    // TASK-0445: the menu stays when the mention goes.
                    at("@forms"), () => {}, pickRow("bot: Forms"), () => console.warn("BOTBS picked menu", rows(), "|", codes())
                ]
                p.push(...bs("BOTBS", 6))
                p.push(key("H"), () => console.warn("BOTBS H menu", rows()), pickRow("command: Help"),
                       () => { console.warn("BOTBS picked Help", codes(), "|", html()); shot("botbs") })
                p.push(at("x @forms"), () => {}, pickRow("bot: Forms"), () => console.warn("BOTBSX picked menu", rows(), "|", codes()))
                p.push(...bs("BOTBSX", 6))
                // An emoji right before the joiner goes whole (Codex review).
                p.push(at("x "), () => c().mentionForTest("@forms"), () => {}, pickRow("bot: Forms"), ...bs("BOTBSE", 4),
                       () => { c().cursorForTest(2); c().mentionForTest("\ud83d\ude00"); console.warn("BOTBSE emoji", rows(), "|", codes()) })
                p.push(...bs("BOTBSE", 2))
                // TASK-0446: Backspace takes a pick back a word at a time.
                for (const [q, row, n] of [["@OST Test Team", "team: OST Test Team", 5], ["@test channel 2", "channel: OST test channel 2", 6],
                                           ["@OST test tag", "tag: OST test tag", 5], ["@" + person, "person: " + person, 2 + person.split(" ").length]]) {
                    p.push(at("x "), () => c().mentionForTest(q), () => {}, pickRow(row),
                           () => console.warn("MENTIONBS", JSON.stringify(row), "picked", codes(), "|", JSON.stringify(links())))
                    p.push(...bs("MENTIONBS " + JSON.stringify(row), n))
                }
                // A caret inside a word takes the whole word.
                p.push(at("x "), () => c().mentionForTest("@OST Test Team"), () => {}, pickRow("team: OST Test Team"),
                       () => { var t = plain(); c().cursorForTest(t.indexOf("Team") + 2); console.warn("MENTIONBS inside at", t.indexOf("Team") + 2) },
                       key("\u0008"), () => console.warn("MENTIONBS inside after", codes(), "|", JSON.stringify(links())))
                // A name kept whole in one link (a suggested action's bot),
                // the caret after a space inside it: one word goes.
                p.push(at("x "), () => c().mentionForTest('<a href="mention:28:t442">Forms for Microsoft Teams</a>&nbsp;'),
                       () => { var t = plain(); c().cursorForTest(t.indexOf("Microsoft")); console.warn("MENTIONBS whole at", t.indexOf("Microsoft")) },
                       key("\u0008"), () => console.warn("MENTIONBS whole after", codes(), "|", JSON.stringify(links())))
                p.push(() => { c().clearForTest(); conversation.posting = false; console.warn("MEDIT done"); Qt.quit() })
                plan = p
            }
            if (step < plan.length) plan[step++]()
        }
    }
    ]
}
