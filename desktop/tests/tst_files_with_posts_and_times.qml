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
    readonly property string third: "19:third0123456789abcdef0123456789@thread.tacv2"
    readonly property string chat: "19:ost-window-a@thread.v2"
    readonly property var post: ({ subject: "Plans", title: "All hands", theme: "3", image: "/tmp/ost-banner.png", imageWidth: 1200, imageHeight: 300, replyPermission: "AuthorAndOwners", crossPost: [top.other] })

    // The chat, whether it is a channel and its layout each follow the open
    // chat on their own, as in Main.qml: in onChatIdChanged the layout is
    // still the last chat's.
    QtObject { id: layouts; readonly property var of: ({ [top.channel]: "Conversational", [top.other]: "Default", [top.third]: "Default" }) }
    Component {
        id: mainC
        Ost.Conversation {
            width: 1000; height: 760
            chatId: chatBackend.currentChatId
            chatName: "Plans channel"
            isChannel: !!layouts.of[chatBackend.currentChatId]
            channelLayout: layouts.of[chatBackend.currentChatId] || ""
        }
    }
    // The kept drafts, by ChatBackend's rules (options_into_drafts,
    // box_options_into_drafts): no draft for a box without text but for a
    // post's fields, and the box's own saves change them only in a draft
    // that has some.
    property var drafts: ({})
    function keptPost(json) { return JSON.parse(json).post || null }
    readonly property var draftRules: ({
        saveDraft: (chat, text) => { if (text.trim()) top.drafts[chat] = Object.assign({}, top.drafts[chat], { text: text }); else delete top.drafts[chat] },
        setDraftOptions: (chat, json) => {
            const d = top.drafts[chat]
            if (!d || !d.post) return
            d.post = top.keptPost(json)
            if (!d.post && !d.text) delete top.drafts[chat]
        },
        keepDraftOptions: (chat, json) => {
            const post = top.keptPost(json)
            if (!top.drafts[chat] && !post) return false
            top.drafts[chat] = Object.assign({ text: "" }, top.drafts[chat], { post: post })
            return true
        },
        draftJson: chat => top.drafts[chat] ? JSON.stringify(top.drafts[chat]) : ""
    })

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

        // A Threads channel's subject is kept with its draft: typed by hand
        // or back with a message that couldn't go, with text or without. It
        // is there after another chat or a Posts channel, after a restart,
        // and through the box's own saves.
        function test_a_threads_subject_is_kept_with_its_draft_data() {
            return [
                { tag: "typed, with text, to a chat", returned: false, text: "hello", next: top.chat },
                { tag: "typed, alone, to a Posts channel", returned: false, text: "", next: top.other },
                { tag: "back with its files and text, to a Posts channel", returned: true, text: "hello", next: top.other },
                { tag: "back with its files alone, to a chat", returned: true, text: "", next: top.chat }
            ]
        }
        function test_a_threads_subject_is_kept_with_its_draft(data) {
            const subject = { threads: true, subject: "Plans" }
            top.drafts = ({})
            chatBackend.mockReturns = Object.assign(base(), top.draftRules)
            chatBackend.currentChatId = top.channel
            const conv = createTemporaryObject(mainC, top)
            verify(conv.threadsLayout)
            const box = conv.composeForTest()
            if (data.returned) chatBackend.composeReturned(top.channel, JSON.stringify({ text: data.text, html: "", media: [], quote: null, importance: "", scheduleAt: 0, post: subject, files: ["/tmp/ost-plan.pdf"] }))
            else { box.formatting = true; box.subject = "Plans"; if (data.text) box.insertText(data.text) }
            compare(box.subject, "Plans")
            // The box's own save, as typing starts it.
            tryVerify(() => !!top.drafts[top.channel] && !!top.drafts[top.channel].post, 2000, "saved with the draft")
            compare(top.drafts[top.channel].post, subject)
            chatBackend.currentChatId = data.next
            compare(box.subject, "", "not the next chat's")
            wait(600)
            compare(top.drafts[data.next], undefined)
            chatBackend.currentChatId = top.channel
            compare(box.subject, "Plans", "back in its channel")
            verify(box.formatting, "its row shows")
            verify(!conv.posting, "no post composer")
            compare(conv.pendingFiles, data.returned ? ["/tmp/ost-plan.pdf"] : [])
            wait(600)
            compare(top.drafts[top.channel].post, subject, "after the box's next save")
            // Started again on another chat, from the kept draft.
            chatBackend.currentChatId = ""
            conv.destroy()
            chatBackend.currentChatId = data.next
            const again = createTemporaryObject(mainC, top)
            chatBackend.currentChatId = top.channel
            compare(again.composeForTest().subject, "Plans", "after a restart")
            // Cleared, or its row closed (Send takes none then): it goes.
            again.composeForTest().subject = ""
            tryVerify(() => !(top.drafts[top.channel] || {}).post, 2000, "cleared")
            chatBackend.currentChatId = ""
        }

        // A half-written message is back in its channel's box whole from
        // wherever you come back, and the box's next save keeps it.
        function test_a_kept_post_comes_back_from_anywhere_data() {
            return [
                { tag: "to a Posts channel from a chat", home: top.other, from: top.chat },
                { tag: "to a Posts channel from another", home: top.other, from: top.third },
                { tag: "to a Posts channel from a Threads channel", home: top.other, from: top.channel },
                { tag: "to a Threads channel from a Posts channel", home: top.channel, from: top.other }
            ]
        }
        function test_a_kept_post_comes_back_from_anywhere(data) {
            const threads = data.home === top.channel
            const fields = threads ? { threads: true, subject: "Plans" } : Object.assign({}, top.post, { crossPost: [top.third] })
            top.drafts = ({})
            chatBackend.mockReturns = Object.assign(base(), top.draftRules)
            chatBackend.currentChatId = data.home
            const conv = createTemporaryObject(mainC, top)
            const box = conv.composeForTest()
            if (threads) { box.formatting = true; box.subject = "Plans" }
            else { conv.posting = true; box.restorePost(fields) }
            box.insertText("hello")
            for (const time of ["first", "second"]) {
                chatBackend.currentChatId = data.from
                compare(top.drafts[data.home], { text: "hello", post: fields }, time + " time left")
                compare(JSON.parse(box.postFields()).subject, "", "not the next chat's")
                verify(!conv.posting)
                chatBackend.currentChatId = data.home
                if (threads) compare([box.subject, box.formatting], ["Plans", true], time + " time back")
                else compare(JSON.parse(box.postFields()), fields, time + " time back")
                compare(conv.posting, !threads, "the post composer")
                wait(1000)
                compare(top.drafts[data.home], { text: "hello", post: fields }, "a second later")
            }
            chatBackend.currentChatId = ""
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
