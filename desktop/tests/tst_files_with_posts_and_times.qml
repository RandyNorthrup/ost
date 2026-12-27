// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A real Conversation's box with files and a channel post's fields, other
// channels or a Threads subject (TASK-1030), on the mock backends: what Send gives the backend,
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

    }
}
