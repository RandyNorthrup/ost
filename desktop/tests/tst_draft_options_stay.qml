// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A quote, delivery option and schedule set in one chat's box stay with
// that chat (TASK-0968): the message sent from the next chat, channel or
// thread opened has none of them, and back in the first they are there, each
// alone and all three, with text in the box or without (an empty box makes
// no draft, so they are kept beside it: KeptBoxes). What a message goes with
// is what the backend was told as its send was asked: a send takes what the
// calls before it set (setReplyQuoteFromBox, setNextImportance,
// setNextSchedule). The real Conversation and ComposeBox; the chat backend's
// drafts are a small store here, by ChatBackend's rules: no draft for a box
// without text, options only into a draft there is. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: stage
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend {
        id: chatBackend
        mockReturns: ({
            saveDraft: (chat, text, html, media) => stage.store(chat, text.trim() ? Object.assign({}, stage.drafts[chat] || {}, { text: text, html: html, media: JSON.parse(media || "[]") }) : null),
            setDraftOptions: (chat, json) => { const d = stage.drafts[chat]; if (d && (d.quote || d.importance || d.scheduleAt)) stage.store(chat, Object.assign({}, d, stage.options(json))) },
            keepDraftOptions: (chat, json) => { const d = stage.drafts[chat]; if (d) stage.store(chat, Object.assign({}, d, stage.options(json))); return !!d },
            draftJson: chat => stage.drafts[chat] ? JSON.stringify(stage.drafts[chat]) : "",
            shownQuote: (chat, json) => stage.masked && json ? JSON.stringify(Object.assign(JSON.parse(json), { sender_name: "Attendee" })) : json
        })
    }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    property var drafts: ({})
    property bool masked: false
    // The plain messages the pane's owner is asked to send, with what was
    // set for them.
    property var plain: []
    function store(chat, d) {
        const all = Object.assign({}, drafts)
        if (d) all[chat] = d; else delete all[chat]
        drafts = all
    }
    function options(json) { const o = JSON.parse(json); return { quote: o.quote || null, importance: o.importance || "", scheduleAt: o.scheduleAt || 0 } }

    readonly property string a: "19:options-a@thread.v2"
    readonly property string b: "19:options-b@thread.v2"
    readonly property string channel: "19:options-c@thread.tacv2"
    readonly property string root1: "1797900000001"
    readonly property var quote: ({ message_id: "1797900000009", sender_mri: "8:orgid:b", sender_name: "OST Test 2", preview: "quoted in A" })
    readonly property real at: 4000000000000

    Component {
        id: paneC
        Ost.Conversation {
            width: stage.width; height: stage.height
            chatName: "OST Test 2"
            // (As Main.qml: a channel shows its posts; the box is there while one is written.)
            isChannel: chatId === stage.channel
            onSend: text => stage.plain = stage.plain.concat([[text].concat(stage.staged())])
        }
    }
    Component { id: threadC; Ost.Conversation { width: stage.width; height: stage.height; pane: true; threadPane: true; isGroup: true; chatName: "Thread"; threadChannel: stage.channel } }

    // What the next send takes, as the backend was last told.
    function last(name) {
        const calls = chatBackend.mockCalls.filter(c => c[0] === name)
        return calls.length ? calls[calls.length - 1][1] : ""
    }
    function staged() { return [last("setReplyQuoteFromBox"), last("setNextImportance"), last("setNextSchedule")] }

    TestCase {
        name: "DraftOptionsStay"
        when: windowShown

        function init() { stage.drafts = ({}); stage.plain = []; stage.masked = false; chatBackend.mockCalls = [] }
        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        function open(component) {
            const pane = createTemporaryObject(component, stage)
            const compose = pane.composeForTest()
            const rich = find(compose, c => c.mockCalls !== undefined && typeof c.exportHtml === "function")
            verify(rich, "the box's rich text")
            // (A word alone has no formatting: RichText's own export.)
            rich.mockReturns = { exportHtml: () => "<p>" + compose.plainText() + "</p>", importHtml: (h, c) => compose.insertHtmlAt(0, h) }
            return pane
        }
        // (Quote, delivery option, schedule: a list, so a failure shows them.)
        function box(pane) {
            const c = pane.composeForTest()
            return [pane.quoting ? pane.quoting.message_id : "", c.importance, c.scheduleAt]
        }
        readonly property var none: ["", "", 0]
        function wanted(set) { return [set.quote ? stage.quote.message_id : "", set.importance || "", set.scheduleAt || 0] }
        // In A: what's set, with its text or an empty box.
        function put(pane, set, text) {
            const c = pane.composeForTest()
            if (text) c.insertText(text)
            if (set.quote) pane.quoting = stage.quote
            if (set.importance) c.importance = set.importance
            if (set.scheduleAt) c.scheduleAt = set.scheduleAt
            compare(box(pane), wanted(set), "set in A")
        }

        function rows() {
            const sets = [
                ["a quote", { quote: true }], ["Urgent", { importance: "urgent" }], ["a schedule", { scheduleAt: stage.at }],
                ["all three", { quote: true, importance: "urgent", scheduleAt: stage.at }]
            ]
            const out = []
            for (const s of sets) for (const text of ["A's words", ""]) out.push({ tag: s[0] + (text ? " with text" : " alone in the box"), set: s[1], text: text })
            return out
        }

        function test_to_another_chat_data() { return rows() }
        function test_to_another_chat(data) {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, data.set, data.text)

            pane.chatId = stage.b
            compare(box(pane), none, "none of them in B's box")
            pane.composeForTest().insertText("for B")
            pane.composeForTest().trySubmit()
            compare(stage.plain, [["for B", "", "", ""]], "what B's message went with")

            pane.chatId = stage.a
            compare(pane.composeForTest().plainText(), data.text)
            compare(box(pane), wanted(data.set), "back in A")
            // And A's own message has them.
            if (!data.text) pane.composeForTest().insertText("for A")
            pane.composeForTest().trySubmit()
            compare(stage.plain.length, 2)
            const went = stage.plain[1]
            compare([went[1] ? JSON.parse(went[1]).message_id : "", went[2], Number(went[3])], wanted(data.set), "what A's message went with")
        }

        function test_to_a_channel_data() { return rows() }
        function test_to_a_channel(data) {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, data.set, data.text)

            pane.chatId = stage.channel
            compare(box(pane), none, "none of them in the channel's box")
            pane.posting = true
            pane.composeForTest().insertText("for the channel")
            pane.composeForTest().trySubmit()
            compare(stage.plain, [["for the channel", "", "", ""]], "what the post went with")

            pane.chatId = stage.a
            compare(box(pane), wanted(data.set), "back in A")
        }

        // A thread pane beside the chat has a box of its own; its next thread
        // is another place too.
        function test_to_a_thread_data() { return rows() }
        function test_to_a_thread(data) {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, data.set, data.text)
            const thread = open(threadC)
            thread.threadRoot = stage.root1; thread.chatId = stage.channel + ";messageid=" + stage.root1
            reply(thread, "a reply")
            put(thread, data.set, data.text)
            thread.threadRoot = "1797900000002"; thread.chatId = stage.channel + ";messageid=1797900000002"
            reply(thread, "another reply")
            thread.threadRoot = stage.root1; thread.chatId = stage.channel + ";messageid=" + stage.root1
            compare(box(thread), wanted(data.set), "back in the first thread")
            compare(box(pane), wanted(data.set), "the chat's box as it was")
        }
        // A reply sent from `thread`'s box goes with none of them.
        function reply(thread, text) {
            compare(box(thread), none, "none of them in the thread's box")
            thread.composeForTest().insertText(text)
            chatBackend.mockCalls = []
            thread.sendForTest()
            const i = chatBackend.mockCalls.findIndex(c => c[0] === "sendThreadReply")
            verify(i >= 0, "the reply went")
            const before = name => { const c = chatBackend.mockCalls.slice(0, i).filter(c => c[0] === name); return c.length ? c[c.length - 1][1] : "" }
            compare([chatBackend.mockCalls[i][5], before("setNextImportance"), before("setNextSchedule")], ["", "", ""], "what the reply went with")
        }

        // An option taken away in A before it's left is gone for good, in an
        // empty box too.
        function test_one_taken_away_stays_away() {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, { quote: true, importance: "urgent" }, "")
            pane.chatId = stage.b; pane.chatId = stage.a
            pane.composeForTest().importance = ""
            pane.chatId = stage.b; pane.chatId = stage.a
            compare(box(pane), [stage.quote.message_id, "", 0])
            pane.quoting = null
            pane.chatId = stage.b; pane.chatId = stage.a
            compare(box(pane), none)
        }

        // A draft that held them and is gone when you return (sent or cleared
        // in another view, or on another device) took them with it.
        function test_they_go_with_the_draft_that_held_them() {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, { quote: true, importance: "urgent", scheduleAt: stage.at }, "A's words")
            pane.chatId = stage.b
            compare(stage.drafts[stage.a].importance, "urgent", "in its draft")
            stage.store(stage.a, null)
            pane.chatId = stage.a
            compare(pane.composeForTest().plainText(), "")
            compare(box(pane), none)
        }

        // A chat deleted, or left, takes its box's options with it.
        function test_they_go_with_a_deleted_chat() {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, { quote: true, importance: "urgent", scheduleAt: stage.at }, "")
            pane.chatId = stage.b
            chatBackend.chatRemoved(stage.a)
            pane.chatId = stage.a
            compare(box(pane), none)
            // Deleted while it's open: nothing is kept as its box is left.
            put(pane, { quote: true, importance: "urgent", scheduleAt: stage.at }, "")
            chatBackend.chatRemoved(stage.a)
            pane.chatId = ""
            pane.chatId = stage.a
            compare(box(pane), none, "deleted while it was open")
        }

        // A clip's message held for its chat holds its options itself: once
        // it went from there, its box has none of them.
        function test_a_held_clips_options_go_with_it() {
            const pane = open(paneC)
            const held = pane.data.find(o => typeof o.heldFor === "function")
            verify(held, "FirstMessageClip")
            pane.chatId = stage.a
            put(pane, { importance: "urgent" }, "")
            pane.composeForTest().videoClip = { id: "", uploading: true, path: "/nowhere/clip.webm", thumb: "" }
            pane.chatId = stage.b
            compare(held.heldFor(stage.a) ? held.heldFor(stage.a).importance : "", "urgent", "held with its message")
            held.drop(stage.a)
            pane.chatId = stage.a
            compare(box(pane), none)
        }

        // The quote of an empty box comes back as its meeting shows it now.
        function test_an_empty_boxs_quote_comes_back_masked() {
            const pane = open(paneC)
            pane.chatId = stage.a
            put(pane, { quote: true }, "")
            pane.chatId = stage.b
            stage.masked = true
            pane.chatId = stage.a
            compare(pane.quoting ? pane.quoting.sender_name : "", "Attendee")
        }
    }
}
