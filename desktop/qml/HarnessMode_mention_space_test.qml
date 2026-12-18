// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --mention-space-test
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

    // --mention-space-test --shots=<dir> (TASK-0449). In OST Test Team's
    // "OST test channel" compose, after "r ": a person (--word-person=<name>,
    // default OST Test 1) and OST test tag picked (SPACE lines: the
    // editor's text as code points and its export), then " y" typed with
    // real keys, then real Backspaces; with --space-chat=<chat name>, the
    // same for Everyone in that group chat. Then the status note: "s @"
    // and the person picked (NOTESPACE lines: its text and count), " y",
    // Backspaces; the page is closed unsaved. Sends and saves nothing.
    Timer {
        running: Qt.application.arguments.indexOf("--mention-space-test") >= 0 && backend.signedIn && chatBackend.teamsJson.length > 2
        interval: 1500; repeat: true
        property int step: 0
        property var plan: null
        onTriggered: {
            const dir = (Qt.application.arguments.find(a => a.startsWith("--shots=")) || "--shots=/tmp").slice(8) + "/"
            const shot = n => window.contentItem.grabToImage(r => r.saveToFile(dir + "mspace-" + n + ".png"))
            const c = () => conversation.composeForTest()
            const cp = t => Array.from(t).map(ch => ch.charCodeAt(0) < 0x80 && ch !== " " ? ch : "U+" + ch.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")).join("")
            const html = () => c().formattedText().replace(/\n/g, " ").replace(/^.*<body[^>]*>/, "").replace(/<\/body>.*$/, "")
            const log = tag => () => console.warn("SPACE", tag, cp(c().plainText()), "|", html())
            const at = q => () => { c().clearForTest(); c().focusEditor(); c().mentionForTest(q) }
            const pickRow = starts => () => {
                var i = c().mentionRowsForTest().findIndex(r => r.indexOf(starts) === 0)
                console.warn("SPACE pick", JSON.stringify(starts), i)
                if (i >= 0) c().pickMentionForTest(i)
            }
            const key = t => () => { c().focusEditor(); draftTyper.typeText(t) }
            const note = tag => () => { var n = titleBar.noteTextForTest(); console.warn("NOTESPACE", tag, cp(n.text), "count", n.count, "|", titleBar.noteHtmlForTest().replace(/\n/g, " ").replace(/^.*<body[^>]*>/, "").replace(/<\/body>.*$/, "")) }
            if (!plan) {
                const team = JSON.parse(chatBackend.teamsJson).find(t => t.name === "OST Test Team")
                const ch = team ? team.channels.find(c => c.name === "OST test channel") : null
                if (!ch) { console.warn("SPACE no channel"); Qt.quit(); return }
                const person = (Qt.application.arguments.find(a => a.startsWith("--word-person=")) || "--word-person=OST Test 1").slice(14)
                const chatName = (Qt.application.arguments.find(a => a.startsWith("--space-chat=")) || "").slice(13)
                const p = [() => { rail.current = "chat"; chatBackend.selectChat(ch.id, ch.name) }, () => { conversation.posting = true }, () => {}]
                const each = (q, row, tag, n) => {
                    p.push(at("r "), () => c().mentionForTest(q), () => {}, pickRow(row), log(tag + " picked"), () => shot(tag),
                           key(" y"), log(tag + " typed"), key("\u0008\u0008"), log(tag + " bs2"))
                    for (var i = 0; i < n; i++) p.push(key("\u0008"), log(tag + " bs" + (i + 3)))
                }
                each("@" + person, "person: " + person, "person", person.split(" ").length + 1)
                each("@OST test tag", "tag: OST test tag", "tag", 4)
                if (chatName) {
                    p.push(() => {
                        // (auto: the first group chat that isn't a meeting's.)
                        var chats = JSON.parse(chatBackend.chatsJson || "[]")
                        var chat = chatName === "auto" ? chats.find(x => /^19:(?!meeting_).*@thread\.v2$/.test(x.id || ""))
                            : chats.find(x => x.name === chatName || x.topic === chatName)
                        console.warn("SPACE chat", chat ? chat.id + " " + chat.name : "none", JSON.stringify(chats.filter(x => /@thread\.v2$/.test(x.id || "")).slice(0, 12).map(x => [x.name, (x.members || []).length, Object.keys(x).join(",")])))
                        conversation.posting = false
                        if (chat) chatBackend.selectChat(chat.id, chat.name || chatName)
                    }, () => {}, () => {})
                    each("@Ev", "everyone: Everyone", "everyone", 2)
                }
                p.push(() => { c().clearForTest(); conversation.posting = false },
                       () => titleBar.profilePageForTest("note"), () => titleBar.noteTypeForTest("s @" + person.split(" ")[0]), () => {}, () => {},
                       () => console.warn("NOTESPACE rows", JSON.stringify(titleBar.notePickerForTest())),
                       () => console.warn("NOTESPACE picked", titleBar.notePickForTest()), note("after pick"), () => shot("note"),
                       () => draftTyper.typeText(" y"), note("typed"), () => draftTyper.typeText("\u0008\u0008"), note("bs2"))
                for (let i = 0; i < 4; i++) p.push(() => draftTyper.typeText("\u0008"), note("bs" + (i + 3)))
                p.push(() => { titleBar.closeProfileForTest(); console.warn("SPACE done"); Qt.quit() })
                plan = p
            }
            if (step < plan.length) plan[step++]()
        }
    }
    ]
}
