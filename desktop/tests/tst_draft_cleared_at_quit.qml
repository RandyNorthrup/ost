// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A quote, Urgent or a schedule that the open chat's draft already carries,
// taken away in its box, and OST quits before the box's next save (400 ms
// after the change): the next start shows none (TASK-0997). The box has
// loaded and saved before that, so nothing but the clearing itself has a
// save on its way; the quit then makes it at once. The real Conversation
// and ComposeBox, and Qt.application's own aboutToQuit; the chat backend's
// drafts are a small store here, by ChatBackend's rules (options only into
// a draft there is). Offscreen (tools/ci/qml-tests.sh).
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
            draftJson: chat => stage.drafts[chat] ? JSON.stringify(stage.drafts[chat]) : ""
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
    function store(chat, d) {
        const all = Object.assign({}, drafts)
        if (d) all[chat] = d; else delete all[chat]
        drafts = all
    }
    function options(json) { const o = JSON.parse(json); return { quote: o.quote || null, importance: o.importance || "", scheduleAt: o.scheduleAt || 0 } }

    readonly property string a: "19:quit-a@thread.v2"
    readonly property var quote: ({ message_id: "1797900000009", sender_mri: "8:orgid:b", sender_name: "OST Test 2", preview: "quoted in A" })
    readonly property real at: 4000000000000
    Component { id: paneC; Ost.Conversation { width: stage.width; height: stage.height; chatName: "OST Test 2" } }

    TestCase {
        name: "DraftClearedAtQuit"
        when: windowShown

        function find(item, test) {
            if (!item) return null
            if (test(item)) return item
            for (let i = 0; i < item.children.length; ++i) {
                const f = find(item.children[i], test)
                if (f) return f
            }
            return null
        }
        function open() {
            const pane = createTemporaryObject(paneC, stage)
            const compose = pane.composeForTest()
            const rich = find(compose, c => c.mockCalls !== undefined && typeof c.exportHtml === "function")
            verify(rich, "the box's rich text")
            rich.mockReturns = { exportHtml: () => "<p>" + compose.plainText() + "</p>", importHtml: (h, c) => compose.insertHtmlAt(0, h) }
            pane.chatId = stage.a
            return pane
        }
        function box(pane) {
            const c = pane.composeForTest()
            return [c.plainText(), pane.quoting ? pane.quoting.message_id : "", c.importance, c.scheduleAt]
        }

        function test_cleared_then_quit_at_once_data() {
            return [
                { tag: "Urgent", kept: { quote: null, importance: "urgent", scheduleAt: 0 }, clear: (pane, c) => { c.importance = "" } },
                { tag: "a quote", kept: { quote: stage.quote, importance: "", scheduleAt: 0 }, clear: (pane, c) => { c.quoteDismissed() } },
                { tag: "a schedule", kept: { quote: null, importance: "", scheduleAt: stage.at }, clear: (pane, c) => { c.scheduleAt = 0 } }
            ]
        }
        function test_cleared_then_quit_at_once(data) {
            stage.drafts = ({ [stage.a]: Object.assign({ text: "A's message", html: "", media: [] }, data.kept) })
            const pane = open()
            const compose = pane.composeForTest()
            compare(box(pane), ["A's message", data.kept.quote ? data.kept.quote.message_id : "", data.kept.importance, data.kept.scheduleAt], "the draft's own in its box")
            // The save its loading set going is over: nothing is on its way.
            chatBackend.mockCalls = []
            tryVerify(() => chatBackend.mockCalls.some(c => c[0] === "setDraftOptions"))
            chatBackend.mockCalls = []

            data.clear(pane, compose)
            verify(!chatBackend.mockCalls.some(c => c[0] === "setDraftOptions"), "not saved yet: the quit comes first")
            Qt.application.aboutToQuit()
            pane.destroy()

            const next = open()
            compare(box(next), ["A's message", "", "", 0], "the next start")
        }
    }
}
