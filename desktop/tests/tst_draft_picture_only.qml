// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A compose box that holds a picture and nothing else (TASK-1003): pasted,
// a sticker or a GIF, it is its chat's draft as a written text is. It is
// kept when another chat opens, back in the box when you return and after a
// restart (a new Conversation over the same drafts), and what Send sends
// then has it; the same in a thread's reply box. The real Conversation and
// ComposeBox; the chat backend's drafts are a small store here, which keeps
// nothing for a box without text as ChatBackend does (store_draft), its
// text and pictures else. HarnessMode_draft_picture_test.qml does it with the
// app's own backend, drafts file and restart. Offscreen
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
            saveDraft: (chat, text, html, media) => {
                const all = Object.assign({}, stage.drafts)
                if (text.trim()) all[chat] = { text: text, html: html, media: JSON.parse(media || "[]") }
                else delete all[chat]
                stage.drafts = all
            },
            draftJson: chat => stage.drafts[chat] ? JSON.stringify(stage.drafts[chat]) : "",
            pasteComposePicture: () => JSON.stringify({ path: stage.picture, width: 64, height: 48 })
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
    readonly property string a: "19:picture-a@thread.v2"
    readonly property string b: "19:picture-b@thread.v2"
    readonly property string channel: "19:picture-c@thread.tacv2"
    readonly property string picture: Qt.resolvedUrl("../../docs/logo_ost.png").toString()

    Component { id: paneC; Ost.Conversation { width: stage.width; height: stage.height; chatName: "OST Test 2" } }
    Component { id: threadC; Ost.Conversation { width: stage.width; height: stage.height; pane: true; threadPane: true; isGroup: true; chatName: "Thread"; threadChannel: stage.channel } }

    TestCase {
        name: "DraftPictureOnly"
        when: windowShown

        function init() { stage.drafts = ({}); chatBackend.mockCalls = [] }
        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        // RichText in the tests is a stand-in that records calls: here it
        // gives the box's HTML (exportHtml, what a draft keeps) and puts the
        // HTML it is given in the box (importHtml), as the real one does.
        function open(component) {
            const pane = createTemporaryObject(component, stage)
            const compose = pane.composeForTest()
            const rich = find(compose, c => c.mockCalls !== undefined && typeof c.exportHtml === "function")
            verify(rich, "the box's rich text")
            rich.mockReturns = { exportHtml: () => compose.editorHtml(), importHtml: (h, c) => compose.insertHtmlAt(0, h) }
            return pane
        }
        function sent(name) { return chatBackend.mockCalls.filter(c => c[0] === name) }
        // The box holds the picture alone, and it's a picture still.
        function holds(compose, src, why) {
            compare(compose.plainText().replace(/\uFFFC/g, "").trim(), "", why + ": nothing but the picture")
            compare(compose.mediaInUse().map(m => m.src), [src], why)
            compare(compose.picturesLost(), false, why)
        }

        function test_a_picture_alone_is_the_chats_draft_data() {
            return [
                { tag: "pasted", src: stage.picture, put: c => verify(c.pastePicture(), "pasted") },
                { tag: "sticker", src: stage.picture + "?sticker", put: c => c.insertMedia({ kind: "sticker", src: stage.picture + "?sticker", title: "Hello", url: "https://example.com/s.png" }) },
                { tag: "gif", src: stage.picture + "?a=1&b=2", put: c => c.insertMedia({ kind: "gif", src: stage.picture + "?a=1&b=2", title: "Wave", url: "https://example.com/g.gif", width: 200, height: 100 }) }
            ]
        }
        function test_a_picture_alone_is_the_chats_draft(data) {
            const pane = open(paneC)
            pane.chatId = stage.a
            data.put(pane.composeForTest())
            holds(pane.composeForTest(), data.src, "put in")

            pane.chatId = stage.b
            compare(pane.composeForTest().mediaInUse().length, 0, "not in the next chat's box")
            compare(pane.composeForTest().plainText(), "")
            pane.chatId = stage.a
            holds(pane.composeForTest(), data.src, "back in its chat")

            // A restart: a new pane, the drafts as they were kept.
            pane.chatId = ""
            const next = open(paneC)
            next.chatId = stage.a
            holds(next.composeForTest(), data.src, "after a restart")

            // Send sends it.
            next.sendForTest()
            const went = sent("sendRichMedia")
            compare(went.length, 1, JSON.stringify(chatBackend.mockCalls.map(c => c[0]).filter(n => n.startsWith("send"))))
            verify(went[0][1].indexOf("<img") >= 0, went[0][1])
            compare(JSON.parse(went[0][2]).map(m => m.src), [data.src], "what Send sends")
        }

        function test_a_picture_alone_in_a_threads_reply_box() {
            const first = stage.channel + ";messageid=1797900000001"
            const pane = open(threadC)
            pane.threadRoot = "1797900000001"; pane.chatId = first
            verify(pane.composeForTest().pastePicture())
            pane.threadRoot = "1797900000002"; pane.chatId = stage.channel + ";messageid=1797900000002"
            compare(pane.composeForTest().mediaInUse().length, 0, "not in the next thread's box")
            compare(Object.keys(stage.drafts), [first], "kept as its thread's draft")

            const next = open(threadC)
            next.threadRoot = "1797900000001"; next.chatId = first
            holds(next.composeForTest(), stage.picture, "after a restart")
            next.sendForTest()
            const went = sent("sendThreadReply")
            compare(went.length, 1)
            compare([went[0][1], went[0][2]], [stage.channel, "1797900000001"])
            compare(JSON.parse(went[0][4]).map(m => m.src), [stage.picture], "what Send sends")
        }
    }
}
