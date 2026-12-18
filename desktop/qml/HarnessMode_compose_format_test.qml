// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --compose-format-test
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

    // --compose-format-test (TASK-0617/0618): in your own chat (or
    // --open-chat=<id>), types into the compose box with real key presses
    // and logs COMPOSE-FMT <case> <box HTML or lists>: caret formatting
    // (Ctrl+B with nothing selected, Ctrl+U in a word), Teams' Markdown
    // autoformat (each pattern, and Ctrl+Z after one), Ctrl+Alt+1/4,
    // Ctrl+K's popover, the ":" emoji list and its pick, a text emoticon,
    // the "/" commands (all, then filtered) and /goto's pill, capturing
    // compose-fmt-<case>.png next to the shot path. Nothing is sent; the
    // box is cleared at the end.
    Timer {
        running: Qt.application.arguments.indexOf("--compose-format-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 1300; repeat: true
        property int step: 0
        property var chat: null
        property int caseNo: 0
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            // (The grab is drawn later: what follows it waits for it.)
            const cap = (tag, then) => { if (!window.shotPath) { if (then) then(); return } window.contentItem.grabToImage(r => { r.saveToFile(window.shotPath.replace(".png", "-compose-fmt-" + tag + ".png")); if (then) then() }) }
            const log = (tag, x) => console.warn("COMPOSE-FMT", tag, JSON.stringify(x))
            const c = conversation.composeForTest()
            const html = () => String(c.exportForTest()).replace(/codeBlockEditor-[0-9a-f-]+/g, "cb")
            const keyOf = (mods, ch) => String.fromCharCode(({ ctrl: 0xE100, ctrlAlt: 0xE200, ctrlShift: 0xE300, altShift: 0xE400 })[mods] + ch.charCodeAt(0))
            const LEFT = "\uE001", ESC = "\u001b"
            const fresh = () => { window.requestActivate(); c.clearForTest(); c.focusEditor() }
            const marks = ["a *bold* x", "a _it_ x", "a ~st~ x", "a `code` x", "a **no** x", "# h", "### h", "> q", "1. n", "- b", "* b", "``` ", "[text](https://example.com) x"]
            if (step === 0) {
                chat = chatList.chats.find(x => want ? x.id === want : x.isSelf) || null
                if (!chat) { log("no chat", want); Qt.quit(); return }
                chatBackend.selectChat(chat.id, chat.name)
            } else if (step === 2) {
                fresh(); draftTyper.typeText("hello " + keyOf("ctrl", "b") + "world" + keyOf("ctrl", "b") + " end")
            } else if (step === 3) {
                log("caret-bold", html())
                cap("caret-bold", () => { fresh(); draftTyper.typeText("alpha beta" + LEFT + LEFT + keyOf("ctrl", "u")) })
            } else if (step === 4) {
                log("word-underline", { html: html(), selected: c.suggestForTest().selection })
                caseNo = 0
            } else if (step >= 5 && step < 5 + 2 * marks.length) {
                const i = Math.floor((step - 5) / 2)
                if ((step - 5) % 2 === 0) { fresh(); draftTyper.typeText(marks[i]) }
                else log("md " + marks[i], html())
            } else if (step === 5 + 2 * marks.length) {
                fresh(); draftTyper.typeText("a *b*" + "\u001a")
            } else if (step === 6 + 2 * marks.length) {
                log("md-undo", html())
                fresh(); draftTyper.typeText("line" + keyOf("ctrlAlt", "1"))
            } else if (step === 7 + 2 * marks.length) {
                log("ctrl-alt-1", html()); draftTyper.typeText(keyOf("ctrlAlt", "1"))
            } else if (step === 8 + 2 * marks.length) {
                log("ctrl-alt-1-again", html()); draftTyper.typeText(keyOf("ctrlAlt", "4"))
            } else if (step === 9 + 2 * marks.length) {
                log("ctrl-alt-4", html())
                cap("quote", () => { fresh(); draftTyper.typeText("some text" + LEFT + LEFT + keyOf("ctrl", "k")) })
            } else if (step === 10 + 2 * marks.length) {
                cap("ctrl-k", () => { draftTyper.typeText(ESC); fresh(); draftTyper.typeText("hi :smi") })
            } else if (step === 11 + 2 * marks.length) {
                log("emoji-list", c.suggestForTest().emoji.slice(0, 8))
                cap("emoji", () => draftTyper.typeText("\n"))
            } else if (step === 12 + 2 * marks.length) {
                log("emoji-picked", html())
                cap("emoji-picked", () => draftTyper.typeText(" :) <3 :smile:"))
            } else if (step === 13 + 2 * marks.length) {
                log("emoticons", html())
                fresh(); draftTyper.typeText("/")
            } else if (step === 14 + 2 * marks.length) {
                const t = c.suggestForTest(); log("slash", { header: t.slashHeader, rows: t.slash })
                cap("slash", () => draftTyper.typeText("s"))
            } else if (step === 15 + 2 * marks.length) {
                const t = c.suggestForTest(); log("slash-s", { open: t.slashOpen, header: t.slashHeader, rows: t.slash })
                cap("slash-s", () => { fresh(); draftTyper.typeText("/goto\n") })
            } else if (step === 16 + 2 * marks.length) {
                log("goto", c.suggestForTest().gotoPill); draftTyper.typeText("perf")
            } else if (step === 17 + 2 * marks.length) {
                log("goto-rows", c.suggestForTest().gotoRows)
                cap("goto", () => c.closeGoto())
            } else if (step === 18 + 2 * marks.length) {
                fresh(); chatBackend.setDraft(chat.id, ""); log("done", c.suggestForTest().enterKey); Qt.quit()
            }
            step++
        }
    }
    ]
}
