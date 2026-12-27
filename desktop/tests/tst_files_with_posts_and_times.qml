// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A real Conversation's box with files and a channel post's fields, other
// channels or a Threads subject (TASK-1030), and with a schedule in a chat's
// own window (TASK-1075), on the mock backends: what Send gives the backend,
// what the box is left with, and what comes back into it when the message
// couldn't go. Offscreen (tools/ci/qml-tests.sh).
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
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string channel: "19:0123456789abcdef0123456789abcdef@thread.tacv2"
    readonly property string other: "19:other0123456789abcdef0123456789@thread.tacv2"
    readonly property string chat: "19:ost-window-a@thread.v2"
    readonly property var post: ({ subject: "Plans", title: "All hands", theme: "3", image: "/tmp/ost-banner.png", imageWidth: 1200, imageHeight: 300, replyPermission: "AuthorAndOwners", crossPost: [top.other] })

    TestCase {
        name: "FilesWithPostsAndTimes"
        when: windowShown

        function opened(props) {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, Object.assign({ width: 1000, height: 760, chatId: "", messages: [] }, props))
            verify(conv)
            return conv
        }
        function base() { return { shownQuote: (chat, q) => q, takeReturned: () => true, sendRefusal: () => "" } }
        function init() { chatBackend.mockReturns = base(); chatBackend.mockCalls = []; chatBackend.windowScheduledJson = ""; chatBackend.chatMembersJson = "" }
        function cleanup() { chatBackend.mockReturns = base() }
        // What `name` was last given before `send` went.
        function before(name, send) {
            const n = chatBackend.mockCalls
            const at = n.findIndex(c => c[0] === send)
            verify(at >= 0, send + " " + JSON.stringify(n.map(c => c[0])))
            const c = n.slice(0, at).filter(c => c[0] === name).pop()
            return c ? c[1] : undefined
        }
        function posts() {
            const conv = opened({ isChannel: true, channelLayout: "Default" })
            conv.chatId = top.channel
            verify(conv.postsLayout, "a posts channel")
            conv.posting = true
            return conv
        }

        function test_a_posts_files_go_with_its_fields() {
            const conv = posts()
            const box = conv.composeForTest()
            box.restorePost(top.post)
            conv.pendingFiles = ["/tmp/ost-plan.pdf"]
            conv.sendCompose()
            compare(JSON.parse(before("setNextPost", "sendFiles")), top.post)
            compare(conv.pendingFiles, [])
            verify(!conv.posting)
            compare(JSON.parse(box.postFields()).subject, "")
        }
        // Couldn't go: its fields and files are back in the open box, the
        // composer open again.
        function test_a_post_that_couldnt_go_is_back_whole() {
            const conv = posts()
            const box = conv.composeForTest()
            conv.posting = false
            chatBackend.composeReturned(top.channel, JSON.stringify({ text: "", html: "", richExport: true, media: [], quote: null, importance: "", scheduleAt: 0, post: top.post, files: ["/tmp/ost-plan.pdf"] }))
            verify(conv.posting)
            compare(JSON.parse(box.postFields()), top.post)
            compare(conv.pendingFiles, ["/tmp/ost-plan.pdf"])
        }
        function test_a_threads_subject_goes_with_files_and_comes_back() {
            const conv = opened({ isChannel: true, channelLayout: "Conversational" })
            conv.chatId = top.channel
            verify(conv.threadsLayout)
            const box = conv.composeForTest()
            box.formatting = true; box.subject = "Plans"
            conv.pendingFiles = ["/tmp/ost-plan.pdf"]
            conv.sendCompose()
            compare(JSON.parse(before("setNextPost", "sendFiles")), { threads: true, subject: "Plans" })
            box.formatting = false; box.subject = ""
            chatBackend.composeReturned(top.channel, JSON.stringify({ text: "", html: "", richExport: true, media: [], quote: null, importance: "", scheduleAt: 0, post: { threads: true, subject: "Plans" }, files: ["/tmp/ost-plan.pdf"] }))
            compare(box.subject, "Plans")
            verify(box.formatting, "the subject's row shows")
            compare(conv.pendingFiles, ["/tmp/ost-plan.pdf"])
        }

        // A chat's own window: Schedule message is offered, its message and
        // its files go at the time, and the next message goes now.
        function test_a_window_schedules_and_its_box_is_empty_after() {
            for (const files of [[], ["/tmp/ost-plan.pdf"]]) {
                init()
                const conv = opened({ popout: true })
                conv.chatId = top.chat
                const box = conv.composeForTest()
                verify(box.scheduleAllowed)
                const at = Date.now() + 3600 * 1000
                box.setHtml("hello")
                box.richForTest().mockReturns = { exportHtml: () => "<p>hello</p>" }
                conv.pendingFiles = files
                box.scheduleAt = at
                conv.sendCompose()
                compare(before("setNextSchedule", files.length ? "sendChatWindowFiles" : "sendChatWindowMessage"), String(at))
                compare(box.scheduleAt, 0, "not the next message's")
            }
        }
        // Not where Teams doesn't offer it: your own chat, a bot's.
        function test_no_schedule_in_your_own_chat_or_a_bots() {
            for (const popout of [false, true]) {
                init()
                const conv = opened({ popout: popout })
                conv.chatId = top.chat
                verify(conv.composeForTest().scheduleAllowed)
                conv.isSelf = true
                verify(!conv.composeForTest().scheduleAllowed, "your own")
                conv.isSelf = false
                const members = [{ mri: "28:00000000-0000-0000-0000-0000000000b0", name: "Bot" }, { mri: "8:orgid:a", name: "Ay", me: true }]
                chatBackend.chatMembersJson = JSON.stringify(members)
                if (popout) conv.windowMembers = members
                verify(!!conv.oneBot)
                verify(!conv.composeForTest().scheduleAllowed, "a bot's")
            }
        }
        // The window's draft keeps the time (its text alone would go at
        // once), gives it back, and lets go of it when it is cleared.
        function test_a_windows_draft_keeps_its_time() {
            const conv = opened({ popout: true })
            conv.chatId = top.chat
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            box.scheduleAt = at
            conv.saveDraft(conv.draftChat)
            const kept = chatBackend.mockCalls.filter(c => c[0] === "keepDraftOptions").pop()
            verify(kept, "kept with the draft")
            compare(kept[1], top.chat)
            compare(JSON.parse(kept[2]).scheduleAt, at)
            box.scheduleAt = 0
            conv.saveDraft(conv.draftChat)
            compare(JSON.parse(chatBackend.mockCalls.filter(c => c[0] === "setDraftOptions").pop()[2]).scheduleAt, 0)
            chatBackend.mockReturns = Object.assign(base(), { draftJson: () => JSON.stringify({ text: "later", scheduleAt: at }) })
            const again = opened({ popout: true })
            again.chatId = top.chat
            compare(again.composeForTest().scheduleAt, at, "shown when the window opens again")
        }
        // Its scheduled messages show in the window, no other chat's.
        function test_a_windows_scheduled_messages_show_in_it() {
            const row = (id, conversation) => ({ id: id, conversation: conversation, send_at_ms: 1900000000000, message: { id: id, text: "later", client_message_id: "c" + id } })
            chatBackend.windowScheduledJson = JSON.stringify([row("1", top.chat), row("2", top.channel)])
            const conv = opened({ popout: true })
            conv.chatId = top.chat
            compare(conv.scheduledItems.map(s => s.draft_id), ["1"])
            // (The main window's list is the open chat's own.)
            const main = opened({ scheduled: [row("3", top.chat)] })
            main.chatId = top.chat
            compare(main.scheduledItems.map(s => s.draft_id), ["3"])
        }
    }
}
