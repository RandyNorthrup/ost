// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// What you do in a chat's own window is done in that chat, whatever the
// main window shows: its name, its people (added, removed, yourself
// leaving) and its link. A real ChatWindow on the mock backends, whose
// calls name the chat. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}); function isGroup(id) { return true } }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string own: "19:ost-own-window@thread.v2"
    readonly property string main: "19:ost-main-window@thread.v2"

    TestCase {
        name: "ChatWindowOwnChat"
        when: windowShown

        /// The calls of `name` since the last clearing, without their name.
        function calls(name) { return chatBackend.mockCalls.filter(c => c[0] === name).map(c => c.slice(1)) }
        /// The item an assistive technology calls `name`, at or under `item`.
        function named(item, name) {
            if (item.visible && item.Accessible.name === name && item.Accessible.role === Accessible.Button) return item
            for (const c of item.children || []) { const f = named(c, name); if (f) return f }
            return null
        }
        /// The chat's own window (its three people loaded) while the main
        /// window shows `open`.
        function opened(open) {
            chatBackend.currentChatId = open
            chatBackend.currentChatName = open ? "The main window's" : ""
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChatWindow.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const w = createTemporaryObject(c, top, { chatId: top.own, chatName: "Its own" })
            verify(w)
            w.show()
            tryVerify(() => w.visible)
            const conv = w.conversationForTest()
            verify(conv.isGroup, "a group chat")
            backend.eventsReply("convmembers:" + top.own, JSON.stringify([
                { name: "Me", mri: "8:orgid:me", me: true }, { name: "Ann", mri: "8:orgid:ann" }, { name: "Ben", mri: "8:orgid:ben" }]))
            compare(conv.chatMembers.length, 3)
            chatBackend.mockCalls = []
            return w
        }
        /// Nothing was asked for the main window's chat.
        function onlyItsOwn() {
            for (const c of chatBackend.mockCalls)
                verify(c.indexOf(top.main) < 0, JSON.stringify(c) + " is the main window's chat")
        }

        function test_does_data() {
            const out = []
            for (const [tag, open] of [["another chat open", top.main], ["no chat open", ""], ["the same chat open", top.own]])
                for (const what of ["name, Enter", "name, Save", "add", "remove", "leave", "link"]) out.push({ tag: what + ": " + tag, what: what, open: open })
            return out
        }
        function test_does(d) {
            const w = opened(d.open), conv = w.conversationForTest()
            if (d.what.indexOf("name") === 0) {
                const button = named(w.contentItem, "Name group chat")
                verify(button, "the header offers Name group chat")
                mouseClick(button)
                const save = () => named(w.contentItem.Window.window.contentItem.parent || w.contentItem, "Save")
                tryVerify(() => !!save())
                keyClick(Qt.Key_A, Qt.ControlModifier)
                for (const k of ["n", "e", "w"]) keyClick(k)
                if (d.what === "name, Enter") keyClick(Qt.Key_Return)
                else mouseClick(save())
                compare(calls("renameChat"), [[top.own, "new"]])
            } else if (d.what === "add") {
                conv.openAddPeople()
                const add = conv.addPeopleForTest()
                tryVerify(() => add.opened)
                compare(add.members, ["8:orgid:me", "8:orgid:ann", "8:orgid:ben"], "its own people aren't offered")
                add.accepted([{ name: "Cat", mri: "8:orgid:cat" }], 7)
                compare(calls("addChatMembers"), [[top.own, "[\"8:orgid:cat\"]", 7]])
            } else if (d.what === "remove") {
                const ask = conv.memberRemoveDialogForTest()
                ask.start({ name: "Ann", mri: "8:orgid:ann" })
                tryVerify(() => ask.opened)
                ask.confirm()
                compare(calls("removeChatMember"), [[top.own, "8:orgid:ann"]])
            } else if (d.what === "leave") {
                const ask = conv.memberRemoveDialogForTest()
                ask.startLeave({ name: "Me", mri: "8:orgid:me", me: true })
                tryVerify(() => ask.opened)
                ask.confirm()
                compare(calls("removeChatMember"), [[top.own, "8:orgid:me"]])
            } else {
                const menu = conv.chatMenuForTest(), i = menu.items.findIndex(x => x.key === "link")
                verify(i >= 0)
                menu.picked(i)
                compare(calls("copyLinkOfChat"), [[top.own, "Its own"]])
            }
            if (d.open !== top.own) onlyItsOwn()
        }

        // Done, the window shows it: its title and header the new name, its
        // people loaded again. Another chat's change is nothing to it.
        function test_shows_what_was_done() {
            const w = opened(top.main), conv = w.conversationForTest()
            const asked = () => backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === "chatMembers")
            const before = asked().length
            chatBackend.chatChangedHere(top.main, "name", "Not this one", "")
            chatBackend.chatChangedHere(top.main, "people", "", "")
            chatBackend.chatChangedHere(top.main, "people", "", "Not here")
            compare([w.title, conv.chatName, asked().length, conv.composeForTest().bannerText], ["Its own", "Its own", before, ""])
            chatBackend.chatChangedHere(top.own, "name", "New name", "")
            compare([w.title, conv.chatName, asked().length], ["New name", "New name", before])
            chatBackend.chatChangedHere(top.own, "people", "", "")
            compare(asked().length, before + 1)
            compare(JSON.parse(asked()[before][3]).thread, top.own)
            compare(conv.chatMembers.length, 3, "the list stays while it loads")
            backend.eventsReply("convmembers:" + top.own, JSON.stringify([{ name: "Me", mri: "8:orgid:me", me: true }]))
            compare(conv.chatMembers.length, 1)
        }

        // Not done: the window says why, and shows what is still so.
        function test_says_what_failed() {
            const w = opened(top.main), conv = w.conversationForTest(), box = conv.composeForTest()
            for (const [change, why] of [["name", "Refused"], ["people", "We couldn't add one or more people to the chat"]]) {
                box.bannerText = ""
                chatBackend.chatChangedHere(top.own, change, "", why)
                compare([box.bannerText, box.bannerDanger], [why, true])
                compare([w.title, conv.chatMembers.length], ["Its own", 3])
            }
        }

        // A name that wasn't saved is back in this window's rename box, with
        // another chat open in the main window (TASK-1013).
        function test_a_name_not_saved_is_back_in_its_box() {
            const w = opened(top.main), conv = w.conversationForTest(), named = "Couldn't rename the chat to \u201cIts new\u201d: No network"
            conv.openRenameForTest()
            tryVerify(() => conv.renameBoxForTest().open)
            tryVerify(() => w.activeFocusItem && w.activeFocusItem.selectAll !== undefined, 1000, "the name field has the keyboard")
            w.activeFocusItem.text = "Its new"
            keyClick(Qt.Key_Return)
            compare(chatBackend.mockCalls.filter(c => c[0] === "renameChat"), [["renameChat", top.own, "Its new"]])
            chatBackend.renameFailed(top.main, "Its new", "Couldn't rename the chat: No network", named)
            compare(conv.renameBoxForTest().open, false, "another chat's")
            chatBackend.renameFailed(top.own, "Its new", "Couldn't rename the chat: No network", named)
            compare(conv.renameBoxForTest(), { open: true, text: "Its new", notice: "Couldn't rename the chat: No network" })
            compare(w.title, "Its own", "its name is still the old one")
        }
    }
}
