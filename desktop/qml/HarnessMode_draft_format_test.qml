// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT
// harness-flags: --draft-format-test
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

    // --draft-format-test: in the test group chat (or --open-chat=<id>), type
    // a draft with every format (bold, italic, underline, strike, inline
    // code, a heading, a quote, lists, a link, a mention, an emoticon, a
    // code block and a table), switch to another chat and back, capture it
    // and check the box's HTML came back as typed. Nothing is sent; the
    // draft stays for the second run. --draft-format-restart: the second
    // run, after a restart: open the chat, capture, check the box against
    // the kept draft, then clear the draft.
    Timer {
        running: Qt.application.arguments.indexOf("--draft-format-test") >= 0 && backend.signedIn && chatList.chats.length > 1
        interval: 2000; repeat: true
        property int step: 0
        property var chat: null
        property string typed: ""
        onTriggered: {
            const restart = Qt.application.arguments.indexOf("--draft-format-restart") >= 0
            const want = (Qt.application.arguments.find(a => a.startsWith("--open-chat=")) || "").slice(12)
            const cap = tag => window.contentItem.grabToImage(r => r.saveToFile(window.shotPath.replace(".png", "-" + tag + ".png")))
            const log = (tag, x) => console.warn("DRAFT-FORMAT", tag, JSON.stringify(x))
            // Code blocks get a new id on every export.
            const same = h => String(h || "").replace(/codeBlockEditor-[0-9a-f-]+/g, "codeBlockEditor-id")
            const c = conversation.composeForTest()
            if (step === 0) {
                chat = (want ? chatList.chats.find(x => x.id === want && harness.testOnlyChat(x)) : harness.testGroupChat()) || null
                if (!chat) { log("no chat", want || "a test group chat"); Qt.quit(); return }
                chatBackend.selectChat(chat.id, chat.name)
            } else if (!restart) {
                if (step === 2) {
                    c.clearForTest(); c.formatting = true
                    c.formatLineForTest("OST draft format test", "heading", "2")
                    c.formatLineForTest("Bold words", "bold", "")
                    c.formatLineForTest("Italic words", "italic", "")
                    c.formatLineForTest("Underlined words", "underline", "")
                    c.formatLineForTest("Struck words", "strike", "")
                    c.formatLineForTest("inline code", "code", "")
                    c.formatLineForTest("Highlighted", "bg", "#FDD472")
                    // Typed for real, so the spaces are as typed.
                    c.formatLineForTest("Spaces:", "", ""); c.focusEditor(); draftTyper.typeText("  two  spaces")
                    c.formatLineForTest("A quoted line", "quote", "")
                    c.formatLineForTest("A bullet", "ul", "")
                    c.formatLineForTest("A numbered item", "ol", "")
                    c.formatLineForTest("", "link", "https://example.com/\tAn example link")
                    c.formatLineForTest("Mention: ", "", "")
                    c.insertMentionOf({ mri: backend.userMri, name: "OST Test 1" })
                    c.insertMedia({ src: "https://statics.teams.cdn.office.net/evergreen-assets/personal-expressions/v2/assets/emoticons/smile/default/20_f.png", kind: "emoji", id: "smile", title: "Smile", unicode: "\u{1F642}" })
                    c.formatLineForTest("", "codeblock", "")
                    c.insertText("let x = 1;")
                    c.formatLineForTest("A table:", "", "")
                    c.tableForTest(2, 2)
                    c.tableFillForTest(["A1", "B1", "A2", "B2"])
                } else if (step === 3) {
                    typed = same(c.exportForTest())
                    log("typed", typed); cap("typed")
                } else if (step === 4) {
                    const other = chatList.chats.find(x => x.id !== chat.id)
                    chatBackend.selectChat(other.id, other.name)
                } else if (step === 5) {
                    const d = (chatBackend.draftsJson ? JSON.parse(chatBackend.draftsJson) : []).find(x => x.id === chat.id)
                    log("listed", d ? d.text : null)
                    log("other chat's box empty", conversation.composeText() === "")
                    cap("other")
                } else if (step === 6) chatBackend.selectChat(chat.id, chat.name)
                else if (step === 7) {
                    const back = same(c.exportForTest())
                    log("same after switching", back === typed)
                    if (back !== typed) log("came back", back)
                    log("regions", c.richRegions)
                    cap("back")
                } else if (step === 8) { conversation.saveDraft(chat.id); Qt.quit() }
            } else {
                if (step === 3) {
                    const kept = JSON.parse(chatBackend.draftJson(chat.id) || "{}")
                    const back = same(c.exportForTest())
                    log("kept", kept.html ? same(kept.html) : null)
                    log("same after restart", !!kept.html && back === same(kept.html))
                    if (back !== same(kept.html)) log("came back", back)
                    log("media", kept.media)
                    log("regions", c.richRegions)
                    cap("restart")
                } else if (step === 4) {
                    c.clear(); chatBackend.setDraft(chat.id, "")
                    log("cleared", !(chatBackend.draftsJson ? JSON.parse(chatBackend.draftsJson) : []).some(x => x.id === chat.id))
                    Qt.quit()
                }
            }
            step++
        }
    }
    ]
}
