// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A personal account's new chat with someone (TASK-1072 #2): its first
// messages with files go with them, or are refused with a word and kept in
// the box; never sent without them. The chat is announced in ChatBackend's
// order (NEW_CHAT_MADE_ORDER: Select, Created, Answered, Reload;
// backend_chat_new_chat_tests.rs checks it): the first message goes at
// Answered, before the chat list has the chat's row; a kept later one goes
// from the box (Conversation.sendKept) once it's empty, after the Reload,
// when the row and the members say who is in it. For a personal account
// the work users in a chat are its outside people (Conversation.outsider):
// a chat with one keeps files only if the row says you made it
// (isCreator). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; personalAccount: true; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context: the chat list's rows.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string chat: "19:new-chat@unq.gbl.spaces"
    function m(text, file) { return { text: text, html: "", media: [], importance: "", files: file ? [file] : [], cloud: [], clip: null } }
    // (No HTML: the box's rich-text import is a stand-in here.)
    // The sends that carried files: [paths].
    function fileSends() {
        return chatBackend.mockCalls.filter(c => c[0] === "sendFiles" || c[0] === "sendFilesHtml").map(c => String(c[1]))
    }

    TestCase {
        name: "NewChatPersonalFirstFiles"
        when: windowShown

        // The chat made for `peer` (a work user here), announced in the
        // backend's order; `creator` is what the reloaded row says.
        function made(peer, creator, here) {
            chatBackend.mockCalls = []
            chatStore.byId = ({})
            chatBackend.chatMembersJson = ""
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            // (Main's: the chats New chat made, NewChatFirstMessages.made.)
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: "", messages: [], chatsMadeHere: here ? [top.chat] : [] })
            verify(conv)
            // Select: the chat opens (its name from the form), no row yet.
            conv.chatId = top.chat; conv.chatName = "OST Test 3"
            // Created: nothing for the pane.
            // Answered: the first message goes from the box.
            conv.adoptAndSend(top.m("one", "/tmp/one.png"))
            // Reload: its row, who it's with, and its members.
            const row = { id: top.chat, name: "OST Test 3", peerMri: peer }
            if (creator !== undefined) row.isCreator = creator
            chatStore.byId = ({ [top.chat]: row })
            conv.chatPhotoId = peer
            chatBackend.chatMembersJson = JSON.stringify([{ mri: peer, name: "OST Test 3" }, { mri: "8:live:me", name: "Me", me: true }])
            return conv
        }

        function test_the_first_message_goes_with_its_files() {
            const conv = made("8:orgid:33333333-3333-3333-3333-333333333333", true, true)
            compare(top.fileSends().length, 1, JSON.stringify(chatBackend.mockCalls.map(c => c[0])))
            verify(top.fileSends()[0].indexOf("/tmp/one.png") >= 0, top.fileSends()[0])
        }

        function test_a_kept_message_after_the_reload_goes_with_its_files_in_a_chat_you_made() {
            const conv = made("8:orgid:33333333-3333-3333-3333-333333333333", true, true)
            verify(conv.sendKept(top.m("two", "/tmp/two.png")), "the box was empty")
            compare(top.fileSends().length, 2)
            verify(top.fileSends()[1].indexOf("/tmp/two.png") >= 0, top.fileSends()[1])
        }

        // The row as the backend lists it when the service's thread
        // doesn't say isCreator (chat.rs: is_creator is the thread's own
        // property): the chat was made here, so its files go.
        function test_a_kept_message_goes_with_its_files_in_a_chat_made_here_whatever_its_row_says() {
            const conv = made("8:orgid:33333333-3333-3333-3333-333333333333", false, true)
            verify(conv.sendKept(top.m("two", "/tmp/two.png")), "the box was empty")
            compare(top.fileSends().length, 2, JSON.stringify(chatBackend.mockCalls.map(c => c[0])))
            verify(top.fileSends()[1].indexOf("/tmp/two.png") >= 0, top.fileSends()[1])
        }

        // A chat you didn't make with a work user (one they started, which
        // New chat opened): its files can't go. The message stays in the
        // box with them and Teams' sentence for the chat, and nothing goes,
        // at Send either, until they're removed; never sent without them.
        function test_a_message_whose_files_cant_go_stays_in_the_box_with_a_word() {
            const conv = made("8:orgid:33333333-3333-3333-3333-333333333333", false, false)
            const box = conv.composeForTest()
            const before = chatBackend.mockCalls.length
            box.bannerText = ""
            verify(conv.sendKept(top.m("two", "/tmp/two.png")))
            const sendsAfter = () => chatBackend.mockCalls.slice(before).filter(c => /^send(Files|FilesHtml|Rich|RichMedia|Message|WithClip)?$/.test(c[0]) || c[0] === "sendRefusal").map(c => c[0])
            compare(sendsAfter(), [], "nothing goes")
            verify(box.plainText().indexOf("two") >= 0, "its text stays in the box")
            compare(conv.pendingFiles, ["/tmp/two.png"], "its files stay in the box")
            compare(box.bannerText, "OST Test 3 is part of an external organization. It's possible they have message-related policies that will apply to the chat.")
            // Send: still nothing, and said again.
            box.bannerText = ""
            conv.sendCompose()
            compare(sendsAfter(), [], "nothing goes at Send")
            verify(box.bannerText.length > 0, "said again")
            // The next kept message waits behind it (the box isn't empty).
            compare(conv.sendKept(top.m("three", "")), false)
        }

        // Teams free (8:live:) isn't outside for a personal account: files go.
        function test_a_kept_message_to_someone_on_teams_free_goes_with_its_files() {
            const conv = made("8:live:teamsfree", undefined)
            verify(conv.sendKept(top.m("two", "/tmp/two.png")))
            compare(top.fileSends().length, 2)
        }
    }
}
