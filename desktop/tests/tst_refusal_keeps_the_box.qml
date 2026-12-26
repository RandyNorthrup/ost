// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A refused sign-in (a_refused_accounts_windows_go, Codex on #976): the
// chats' boxes save what they hold whole first (boxesSaveDue), then the boxes
// kept beside a draft (draftsDue), then the drafts are sealed, and only then
// does what the window shows of the account go (forget_shown_account): among
// it the open chat, whose id goes to "" as the chat backend's does. The pane
// kept its box as that chat's draft at boxesSaveDue, and leaving its chat
// sealed writes nothing: the same account signing in again finds its text,
// picture, quote and schedule back in that chat's box. The chat backend's
// drafts are a small store here, kept as ChatBackend keeps them (text, HTML,
// pictures; quote, flag, schedule), keeping nothing while sealed.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend {
        id: chatBackend
        mockReturns: ({
            saveDraft: (chat, text, html, media) => top.keep(chat, text.trim() ? { text: text, html: html, media: JSON.parse(media || "[]") } : { text: "", html: "", media: [] }),
            setDraftOptions: (chat, options) => top.keepOptions(chat, JSON.parse(options)),
            keepDraftOptions: (chat, options) => { top.keepOptions(chat, JSON.parse(options)); return true },
            draftJson: chat => top.drafts[chat] && (top.drafts[chat].text || top.drafts[chat].quote || top.drafts[chat].scheduleAt > 0) ? JSON.stringify(top.drafts[chat]) : ""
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
    property bool sealed: false
    function keep(chat, d) {
        if (sealed) return
        const all = Object.assign({}, drafts)
        all[chat] = Object.assign({}, all[chat] || {}, d)
        drafts = all
    }
    function keepOptions(chat, o) { keep(chat, { quote: o.quote || null, importance: o.importance || "", scheduleAt: o.scheduleAt || 0 }) }

    readonly property string chat: "19:refused@thread.v2"
    readonly property string picture: Qt.resolvedUrl("../../docs/logo_ost.png").toString()
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:b", sender_name: "OST Test 2", preview: "quoted" })
    readonly property real at: 1900000000000

    // As Main.qml has it: the pane shows the chat backend's open chat.
    Ost.Conversation { id: pane; anchors.fill: parent; chatId: chatBackend.currentChatId }

    TestCase {
        name: "RefusalKeepsTheBox"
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
        function box() { return find(pane, i => typeof i.setDraftState === "function" && typeof i.mediaInUse === "function") }
        // RichText in the tests is a stand-in that records calls: here it
        // gives the box's HTML (exportHtml, what a draft keeps) and puts the
        // HTML it is given (importHtml, a kept draft's) in the box, as the
        // real one does (tst_compose_edit_draft's fakeRich).
        function richLoads(compose) {
            const r = find(compose, c => c.mockCalls !== undefined && typeof c.exportHtml === "function")
            verify(r, "the box's rich text")
            // (The box's own text: the TextEdit holding what plainText reads.)
            const input = () => find(compose, c => typeof c.getFormattedText === "function" && c.length > 0 && c.getText(0, c.length) === compose.plainText())
            r.mockReturns = { exportHtml: () => input() ? input().getFormattedText(0, input().length) : "", importHtml: (h, c) => compose.insertHtmlAt(0, h) }
        }

        function test_the_same_account_after_a_refusal_finds_its_box_as_it_left_it() {
            chatBackend.currentChatId = top.chat
            const compose = box()
            verify(compose, "the pane's compose box")
            richLoads(compose)
            // Typed, a picture pasted, a quote and a schedule set.
            compose.setDraftState({ qtHtml: true, html: "<p>still here <img src=\"" + top.picture + "\"></p>", media: [{ src: top.picture }] })
            pane.quoting = top.quote
            compose.scheduleAt = top.at
            compare(compose.mediaInUse().length, 1, "the picture is in the box")

            // The refusal: the box saves whole, the drafts are sealed, then
            // the open chat goes (forget_shown_account).
            chatBackend.boxesSaveDue()
            chatBackend.draftsDue()
            top.sealed = true
            chatBackend.currentChatId = ""
            const kept = top.drafts[top.chat]
            verify(kept, "the box is kept as its chat's draft")
            verify(kept.text.indexOf("still here") >= 0, "its text")
            compare(kept.media.length, 1, "its picture")
            compare(kept.media[0].src, top.picture)
            compare(kept.quote.message_id, top.quote.message_id, "its quote")
            compare(kept.scheduleAt, top.at, "its schedule")
            compare(pane.quoting, null, "nothing of it shows with no chat open")
            compare(compose.scheduleAt, 0)

            // The same account signed in again, the chat opened.
            top.sealed = false
            chatBackend.currentChatId = top.chat
            verify(compose.plainText().indexOf("still here") >= 0, "the text is back")
            compare(compose.mediaInUse().length, 1, "the picture is back")
            compare(compose.mediaInUse()[0].src, top.picture)
            compare(pane.quoting ? pane.quoting.message_id : "", top.quote.message_id, "the quote is back")
            compare(compose.scheduleAt, top.at, "the schedule is back")
        }
    }
}
