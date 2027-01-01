// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A group chat made in Skype has an id like a team's old channel
// ("…@thread.skype"). Its window, the chat app's window, the search preview
// and the share form take it for a group, as the chat list and the backend
// tell them (TASK-1375); a one-to-one chat with a thread's id and an old
// channel aren't. (The main window: the flow skype-group.)
Item {
    id: top
    width: 1200
    height: 900

    readonly property string skype: "19:oldcrew@thread.skype"
    readonly property string channel: "19:oldchannel@thread.skype"
    readonly property string single: "19:uni01_free@thread.v2"
    function group(id) { return id === top.skype }

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend; mockReturns: ({ isGroupThread: id => top.group(id) }) }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What they still read from Main.qml's context.)
    QtObject {
        id: chatStore
        property var list: [
            { id: top.skype, name: "Old crew", isGroup: true },
            { id: top.single, name: "Old friend", isGroup: false },
            { id: "19:a_b@unq.gbl.spaces", name: "Old colleague", isGroup: false },
            { id: "48:notes", name: "Old me", isGroup: false, isSelf: true }
        ]
        readonly property var byId: { const m = ({}); for (const c of list) m[c.id] = c; return m }
        function isGroup(id) { return top.group(id) }
    }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    Component { id: chatWindow; Ost.ChatWindow {} }
    Component { id: coreWindow; Ost.CoreAppWindow {} }
    Component { id: searchPreview; Ost.SearchPreview { width: 500; height: 800 } }
    Component { id: shareForm; Ost.ShareForm {} }

    TestCase {
        name: "SkypeGroupShown"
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
        function conversation(scope) { return find(scope, i => i.chatMembers !== undefined && i.isGroup !== undefined && i.chatId !== undefined) }
        function windows_data() {
            return [{ tag: "a Skype group", id: top.skype, group: true }, { tag: "a one-to-one chat with a thread's id", id: top.single, group: false }]
        }

        function test_a_chats_own_window_data() { return windows_data() }
        function test_a_chats_own_window(d) {
            const w = createTemporaryObject(chatWindow, top, { chatId: d.id, chatName: "Old" })
            const c = conversation(w.contentItem)
            verify(c, "its conversation")
            compare(c.isGroup, d.group)
        }

        function test_the_chat_apps_window_data() { return windows_data() }
        function test_the_chat_apps_window(d) {
            const w = createTemporaryObject(coreWindow, top, { app: "chat", appName: "Chat" })
            w.show()
            w.showChat(d.id, "Old")
            const c = conversation(w.contentItem)
            verify(c, "its conversation")
            compare(c.chatId, d.id)
            compare(c.isGroup, d.group)
        }

        function test_the_search_preview_data() { return windows_data().concat([{ tag: "an old channel's thread", id: top.channel, group: false }]) }
        function test_the_search_preview(d) {
            const all = {}
            all["win:" + d.id] = [{ id: "1", sender: "OST Test", senderMri: "8:orgid:t", content: "Hello", time: "2026-12-20T10:00:00Z", mine: false }]
            chatBackend.threadWindowsJson = JSON.stringify(all)
            const p = createTemporaryObject(searchPreview, top, { chatName: "Old", hit: { thread: d.id, id: "1" } })
            const picture = find(p, i => i.group !== undefined && i.photoId !== undefined && i.name === "Old" && i.size === 32)
            verify(picture, "the header's picture")
            compare(picture.group, d.group, "the picture")
            const c = conversation(p)
            verify(c, "its conversation")
            compare(c.isGroup, d.group, "the conversation")
        }

        function test_the_share_form_offers_it() {
            const f = createTemporaryObject(shareForm, top)
            f.query = "old"
            // (Colleagues are found as people; your own chat isn't offered.)
            compare(f.chats.map(c => c.name), ["Old crew", "Old friend"])
        }
    }
}
