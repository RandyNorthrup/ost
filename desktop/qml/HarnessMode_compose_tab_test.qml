// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --compose-tab-test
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

    // --compose-tab-test [--open-chat=<id>] (TASK-1110): what a real Tab
    // key (draftTyper, as the keyboard sends it: Key_Tab with "\t") does in
    // the message box with the real rich editor, in a test chat: a list
    // item, a code block, a table's cells (and its last cell), the mention
    // picker open, text, and the empty box. Each logged as COMPOSE-TAB
    // <case> <before|after> {box: the keyboard still in the box, focus: where
    // it is, text, html, table}. Nothing is sent; the box is emptied and
    // the chat's draft cleared at the end.
    Timer {
        running: Qt.application.arguments.indexOf("--compose-tab-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        property var chat: null
        readonly property var plan: ["list", "code", "table", "mention", "text", "empty"]
        function box() { return conversation.composeForTest() }
        function tab() { box().focusEditor(); draftTyper.typeText("\uE007") }
        function log(name, when) {
            const c = box(), f = window.activeFocusItem, ed = conversation.input
            console.warn("COMPOSE-TAB", name, when, JSON.stringify({
                box: !!ed && ed.activeFocus,
                focus: f ? String(f).split("(")[0] + " " + (f.Accessible.name || "") : "",
                text: ed ? ed.getText(0, ed.length) : "",
                html: String(c.exportForTest() || "").slice(0, 600),
                table: !!(c.richState && c.richState.table),
                picker: c.mentionPickerForTest().opened
            }))
        }
        function setUp(name) {
            const c = box()
            if (name === "list") { c.formatting = true; c.formatLineForTest("item one", "ul", "") }
            else if (name === "code") { c.formatting = true; c.formatLineForTest("", "codeblock", ""); c.insertText("x = 1") }
            else if (name === "table") c.tableForTest(2, 2)
            else if (name === "mention") { c.focusEditor(); c.mentionPickerForTest().open() }
            else if (name === "text") c.insertText("hello world")
            else c.focusEditor()
        }
        onTriggered: {
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const c = box()
            if (step === 0) {
                chat = (want ? chatList.chats.find(x => x.id === want && harness.testOnlyChat(x)) : harness.testGroupChat()) || null
                if (!chat) { console.warn("COMPOSE-TAB no chat", want || "a test group chat"); Qt.quit(); return }
                chatBackend.selectChat(chat.id, chat.name)
            } else if (step >= 2 && step < 2 + plan.length * 3) {
                const name = plan[Math.floor((step - 2) / 3)]
                const at = (step - 2) % 3
                if (at === 0) { c.clearForTest(); setUp(name); log(name, "before") }
                else if (at === 1) tab()
                else {
                    log(name, "after")
                    // A table: Tab on through its cells, and from the last one.
                    if (name === "table") { for (let i = 0; i < 2; i++) tab(); log(name, "at the last cell"); tab(); log(name, "after the last cell") }
                }
            } else if (step === 2 + plan.length * 3) {
                c.clearForTest(); conversation.saveDraft(chat.id); Qt.quit()
            }
            step++
        }
    }
    ]
}
