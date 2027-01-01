// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A chat with members no lookup gives a name (a deleted account, a refused
// request; TASK-1350): the People list names them "Unknown user" and the
// header counts them, the lists to pick from by name leave them out, and a
// window of its own asks for their names again. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 700
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ picture: "", regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    Component { id: convoC; Ost.Conversation { width: 700; height: 700; isGroup: true; chatName: "Launch" } }
    Component { id: findC; Ost.FindPane { width: 360; height: 700 } }

    TestCase {
        name: "UnknownMembers"
        when: windowShown

        readonly property string chat: "19:launch@thread.v2"
        readonly property var me: ({ mri: "8:orgid:me", name: "Me", mail: "", me: true })
        readonly property var ann: ({ mri: "8:orgid:ann", name: "Ann", mail: "ann@example.test" })
        readonly property var lost: ({ mri: "8:orgid:lost", name: "", mail: "" })
        readonly property var free: ({ mri: "8:live:free", name: "", mail: "", external: true })

        function names(list) { return list.map(m => m.name) }
        function asked() { return backend.mockCalls.filter(c => c[0] === "eventsRequest" && c[1] === "chatMembers").length }
        function init() { backend.mockCalls = []; chatBackend.chatMembersJson = "" }

        function test_the_people_list_and_the_count_have_everyone() {
            const c = createTemporaryObject(convoC, top, { chatId: chat })
            chatBackend.chatMembersJson = JSON.stringify([me, lost, ann, free])
            compare(names(c.detailsMembers()), ["Me", "Unknown user", "Ann", "Unknown user"])
            compare(c.rosterCountForTest(), 4)
            // Theirs to remove, and already in the chat for Add people.
            compare(c.detailsMembers()[1].mri, lost.mri)
            c.openAddPeople()
            compare(c.addPeopleForTest().members, [me.mri, lost.mri, ann.mri, free.mri])
            c.addPeopleForTest().close()
        }

        function test_a_list_to_pick_from_by_name_leaves_them_out() {
            const c = createTemporaryObject(convoC, top, { chatId: chat })
            chatBackend.chatMembersJson = JSON.stringify([me, lost, ann, free])
            compare(names(c.composeForTest().mentionables), ["Ann"])
            compare(c.composeForTest().memberCount, 4)
            compare(c.memberName(lost.mri), "")
            const f = createTemporaryObject(findC, top, { chatId: chat, members: [me, lost, ann, free] })
            compare(names(f.fromPeopleForTest()), ["Me", "Ann"])
        }

        // A Teams free person without a name: the chat's name, as before.
        function test_who_a_request_is_from() {
            const c = createTemporaryObject(convoC, top, { chatId: chat, isGroup: false, chatPhotoId: free.mri })
            chatBackend.chatMembersJson = JSON.stringify([me, free])
            verify(c.externalChat)
            compare(c.externalPerson.name, "Launch")
        }

        // A chat with a bot that only sends notifications takes no messages.
        function test_a_chat_with_a_bot_that_takes_no_messages() {
            const c = createTemporaryObject(convoC, top, { chatId: chat, isGroup: false })
            const bot = { mri: "28:news", name: "", mail: "" }
            chatBackend.mockCalls = []
            chatBackend.chatMembersJson = JSON.stringify([me, bot])
            compare(chatBackend.mockCalls.filter(m => m[0] === "loadBotMessaging").map(m => m.slice(1)), [[chat, bot.mri]])
            compare(c.composeForTest().blockedText, "")
            chatBackend.botMessagingKnown(chat, true)
            compare(c.composeForTest().blockedText, "You cannot send messages to this bot")
            // Not one to mention, and by its messages' name in the list.
            compare(names(c.composeForTest().mentionables), [])
            c.messages = [{ id: "1", kind: "message", text: "News", html: "News", sender: "Newsbot", sender_mri: bot.mri, time: "2026-12-23T10:00:00Z", files: [] }]
            compare(names(c.detailsMembers()), ["Me", "Newsbot"])
        }

        function reply(members) { backend.eventsReply("convmembers:" + chat, JSON.stringify(members)) }
        // (One short step at a time, the next one far off: a slow run counts
        // the same.)
        readonly property int far: 600000
        function test_a_window_asks_for_the_names_again() {
            const c = createTemporaryObject(convoC, top, { popout: true, namesAgain: [20, far], chatId: chat })
            c.loadWindowChat()
            const first = asked()
            verify(first > 0)
            // Everyone has a name (a bot has none here): nothing to ask.
            reply([me, ann])
            compare(c.namesTimerForTest().running, false)
            reply([me, { mri: "28:news", name: "", mail: "" }])
            compare(c.namesTimerForTest().running, false)
            compare(asked(), first)
            reply([me, ann, lost])
            tryVerify(() => asked() === first + 1)
            compare(c.namesTimerForTest(), { running: true, interval: far })
            // Still nobody knows them: once more, then no more.
            reply([me, ann, lost])
            c.namesAgain = [20, 20]
            tryVerify(() => asked() === first + 2)
            reply([me, ann, lost])
            compare(c.namesTimerForTest().running, false)
            compare(asked(), first + 2)
            compare(names(c.detailsMembers()), ["Me", "Ann", "Unknown user"])
            // The chat's list read anew starts over.
            c.loadWindowChat()
            reply([me, ann, lost])
            compare(c.namesTimerForTest(), { running: true, interval: 20 })
        }
        function test_a_name_that_came_ends_it() {
            const c = createTemporaryObject(convoC, top, { popout: true, namesAgain: [20, far], chatId: chat })
            c.loadWindowChat()
            const first = asked()
            reply([me, lost])
            tryVerify(() => asked() === first + 1)
            verify(c.namesTimerForTest().running)
            reply([me, { mri: lost.mri, name: "Lou", mail: "" }])
            compare(c.namesTimerForTest().running, false)
            compare(names(c.detailsMembers()), ["Me", "Lou"])
        }
        // The main window's own list is the backend's to read again.
        function test_the_main_windows_chat_asks_nothing_here() {
            const c = createTemporaryObject(convoC, top, { namesAgain: [20, 20], chatId: chat })
            chatBackend.chatMembersJson = JSON.stringify([me, lost])
            compare(c.namesTimerForTest().running, false)
            compare(asked(), 0)
        }
    }
}
