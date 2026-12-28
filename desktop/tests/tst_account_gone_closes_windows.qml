// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A refused sign-in saves what a chat's window holds first (boxesSaveDue), as
// it is still the same account's. Another account's load or sign-in
// (views_of_another_go, Codex on #976)
// seals the drafts, says accountGone, takes the main window's views, then
// opens the new account's drafts. A chat's own window holding the account
// before's chat closes on accountGone, its box letting go of the chat first:
// nothing of what was typed there is kept, then or once the drafts are
// opened again (its 400 ms save never comes after). The chat backend's
// drafts are a small store here that keeps nothing while sealed, as
// ChatBackend's. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 400
    height: 300

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend {
        id: chatBackend
        mockReturns: ({
            saveDraft: (chat, text, html, media) => top.keep(chat, { text: text }),
            setDraftOptions: (chat, options) => top.keep(chat, JSON.parse(options)),
            keepDraftOptions: (chat, options) => { top.keep(chat, JSON.parse(options)); return true },
            draftJson: chat => ""
        })
    }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}); function isGroup(id) { return true } }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    property bool sealed: false
    property var kept: []
    function keep(chat, d) {
        if (sealed) return
        if (d.text !== undefined && String(d.text).trim()) kept = kept.concat([[chat, String(d.text)]])
    }

    readonly property string chat: "19:popped@thread.v2"
    // What the backend shows in the chat's window (threadWindowsJson).
    function shownJson() {
        const m = { id: "1", sender: "OST Test", senderMri: "8:orgid:t", content: "Hello", time: new Date().toISOString(), mine: false }
        const all = {}; all["win:" + top.chat] = [m]
        return JSON.stringify(all)
    }
    Component { id: chatWindow; Ost.ChatWindow {} }
    Component { id: coreWindow; Ost.CoreAppWindow {} }

    TestCase {
        name: "AccountGoneClosesWindows"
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

        function test_a_chat_window_of_the_account_before_keeps_nothing() {
            top.kept = []
            // As Main.qml opens one (openChatWindow) and lets it go.
            const w = chatWindow.createObject(null, { chatId: top.chat, chatName: "Popped" })
            verify(w, "the chat's window")
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            w.show()
            const box = find(w.contentItem, i => typeof i.setDraftState === "function" && typeof i.mediaInUse === "function")
            verify(box, "its compose box")
            // Typed in the account before's chat: its 400 ms save is on its way.
            box.setDraftState({ text: "A's words" })
            compare(box.plainText(), "A's words")

            // views_of_another_go: sealed, accountGone, ..., opened again.
            top.sealed = true
            chatBackend.accountGone()
            verify(closed, "the window closed at once")
            top.sealed = false
            wait(700)
            compare(top.kept, [], "nothing of A's box kept, then or after the drafts opened")
        }

        // Chat in a window of its own (CoreAppWindow, the app bar's "Open in
        // new window"; Codex security review on #976): its chat list and the
        // chat picked there are the account before's. At accountGone its box
        // lets go of the chat and the window closes: nothing typed is kept.
        function test_the_chat_apps_window_closes_with_its_chat() {
            top.kept = []
            chatBackend.threadWindowsJson = top.shownJson()
            const w = coreWindow.createObject(null, { app: "chat", appName: "Chat" })
            verify(w, "Chat's own window")
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            w.show()
            w.showChat(top.chat, "Popped")
            compare(w.chatId, top.chat)
            const box = find(w.contentItem, i => typeof i.setDraftState === "function" && typeof i.mediaInUse === "function")
            verify(box, "its compose box")
            box.setDraftState({ text: "A's words" })
            compare(box.plainText(), "A's words")

            top.sealed = true
            chatBackend.accountGone()
            verify(closed, "the window closed at once")
            top.sealed = false
            wait(700)
            compare(top.kept, [], "nothing of A's box kept, then or after the drafts opened")
        }

        // The same refusal with Chat in a window of its own (CoreAppWindow).
        function test_a_refusal_keeps_what_was_typed_in_the_chat_apps_window() {
            top.kept = []
            chatBackend.threadWindowsJson = top.shownJson()
            const w = coreWindow.createObject(null, { app: "chat", appName: "Chat" })
            verify(w, "Chat's own window")
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            w.show()
            w.showChat(top.chat, "Popped")
            const box = find(w.contentItem, i => typeof i.setDraftState === "function" && typeof i.mediaInUse === "function")
            verify(box, "its compose box")
            box.setDraftState({ text: "A's words" })
            compare(top.kept, [], "not saved yet: its 400 ms save is on its way")

            chatBackend.boxesSaveDue()
            chatBackend.draftsDue()
            top.sealed = true
            chatBackend.threadWindowsJson = "{}"
            chatBackend.accountGone()
            verify(closed, "the window closed before the sign-in page")
            compare(top.kept, [[top.chat, "A's words"]], "saved before the seal, once")
            top.sealed = false
            wait(700)
            compare(top.kept, [[top.chat, "A's words"]])
        }

        // A refused sign-in (a_refused_accounts_windows_go): boxesSaveDue,
        // draftsDue, sealed, the views go, accountGone. What was typed in a chat's own
        // window just before (its 400 ms save still on its way) is the same
        // account's: kept, once, for A signing in again.
        function test_a_refusal_keeps_what_was_typed_in_a_chat_window() {
            top.kept = []
            chatBackend.threadWindowsJson = top.shownJson()
            const w = chatWindow.createObject(null, { chatId: top.chat, chatName: "Popped" })
            verify(w, "the chat's window")
            let closed = false
            w.closing.connect(() => { closed = true; w.destroy() })
            w.show()
            const box = find(w.contentItem, i => typeof i.setDraftState === "function" && typeof i.mediaInUse === "function")
            verify(box, "its compose box")
            box.setDraftState({ text: "A's words" })
            compare(top.kept, [], "not saved yet: its 400 ms save is on its way")

            chatBackend.boxesSaveDue()
            chatBackend.draftsDue()
            top.sealed = true
            // (forget_shown_account: what the windows showed, published
            // again empty, after the seal and before accountGone.)
            chatBackend.threadWindowsJson = "{}"
            chatBackend.accountGone()
            verify(closed, "the window closed before the sign-in page")
            // (Under that window's own key: its message is in no other box,
            // TASK-1112.)
            compare(top.kept, [[top.chat + ";window", "A's words"]], "saved before the seal")
            // A signs in again: the drafts open, nothing more comes.
            top.sealed = false
            wait(700)
            compare(top.kept, [[top.chat + ";window", "A's words"]])
        }
    }
}
