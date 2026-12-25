// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A time set in a box stays with the box's kept files when another chat
// opens (TASK-0978): files and a time with no text have no draft to keep
// the time, and 0.6.2 to 0.6.7 brought the files back without it, so Send
// sent them at once. Now the time (and the quote and delivery option) is
// kept with the files and the card (Conversation's leaveBox, arriveBox;
// BoxCard.leaveOptions) and Send refuses files with a time as it does
// without a switch, a time that passed while away too. A real
// Conversation on the mock backends. Offscreen (tools/ci/qml-tests.sh).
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

    readonly property string a: "19:ost-time-a@thread.v2"
    readonly property string b: "19:ost-time-b@thread.v2"
    readonly property var poll: ({ url: "", app_id: "polls", app_name: "Polls", app_icon: "", content_type: "application/vnd.microsoft.card.adaptive",
                                   content: { type: "AdaptiveCard", body: [{ type: "TextBlock", text: "Lunch?" }] }, anonymous: false, fromApp: true })
    readonly property var quote: ({ message_id: "1797900000001", sender_mri: "8:orgid:a", sender_name: "Ay", preview: "quoted" })

    // Every call that would send something.
    function sends(from) {
        return chatBackend.mockCalls.slice(from).filter(c => /^send/.test(c[0]) && c[0] !== "sendRefusal" && c[0] !== "sendTyping").map(c => c[0])
    }

    TestCase {
        name: "BoxKeepsItsTimeOverASwitch"
        when: windowShown

        function opened() {
            chatBackend.mockCalls = []
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: "", messages: [] })
            verify(conv)
            conv.chatId = top.a
            return conv
        }
        function away(conv) { conv.chatId = top.b; conv.chatId = top.a }

        function test_files_and_a_time_come_back_together_and_send_refuses_them() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3 * 3600 * 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.chatId = top.b
            compare(conv.pendingFiles, [], "never in the next chat's box")
            compare(box.scheduleAt, 0, "nor its time")
            conv.chatId = top.a
            compare(conv.pendingFiles, ["/tmp/ost-time-plan.pdf"])
            compare(box.scheduleAt, at, "the time is back with them")
            const before = chatBackend.mockCalls.length
            box.bannerText = ""
            conv.sendCompose()
            compare(top.sends(before), [], "nothing goes at once")
            verify(box.bannerText.indexOf("Files can't go with a scheduled message yet.") === 0, box.bannerText)
        }

        // Set for 2:00, back at 2:10: what a past time does without a
        // switch (Send refuses files with a time), never "now".
        function test_a_time_that_passed_while_away_doesnt_send_at_once() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 1000
            conv.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            box.scheduleAt = at
            conv.chatId = top.b
            wait(1100)
            conv.chatId = top.a
            compare(box.scheduleAt, at)
            verify(box.scheduleAt < Date.now(), "it has passed")
            const before = chatBackend.mockCalls.length
            conv.sendCompose()
            compare(top.sends(before), [], "nothing goes at once")
        }

        // An app's card picked with a time, and a quote and Urgent with the
        // files: each back as it was.
        function test_a_card_quote_and_urgent_come_back_with_the_box() {
            const conv = opened()
            const box = conv.composeForTest()
            const at = Date.now() + 3600 * 1000
            box.appCard = top.poll
            box.scheduleAt = at
            away(conv)
            compare(box.appCard.app_id, "polls")
            compare(box.scheduleAt, at)
            conv.chatId = top.b
            conv.pendingFiles = ["/tmp/ost-time-b.txt"]
            conv.quoting = top.quote
            box.importance = "urgent"
            conv.chatId = top.a
            compare([conv.quoting, box.importance, box.scheduleAt], [null, "", at], "chat A's own, not B's")
            conv.chatId = top.b
            compare(conv.quoting, top.quote)
            compare(box.importance, "urgent")
            compare(box.scheduleAt, 0)
        }

        // Nothing kept (no files, card or cloud file): no time comes back
        // into an empty box, and the next chat's box starts with none.
        function test_a_time_alone_isnt_carried_anywhere() {
            const conv = opened()
            const box = conv.composeForTest()
            box.scheduleAt = Date.now() + 3600 * 1000
            conv.chatId = top.b
            compare(box.scheduleAt, 0)
            conv.chatId = top.a
            compare(box.scheduleAt, 0)
        }

        // A box that opens anew (OST started again): nothing of the last
        // one's files or time, so nothing can go early.
        function test_a_new_box_has_neither() {
            const first = opened()
            first.pendingFiles = ["/tmp/ost-time-plan.pdf"]
            first.composeForTest().scheduleAt = Date.now() + 3600 * 1000
            const conv = opened()
            compare(conv.pendingFiles, [])
            compare(conv.composeForTest().scheduleAt, 0)
        }
    }
}
