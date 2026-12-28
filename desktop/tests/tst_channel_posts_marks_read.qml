// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A post on the screen with replies you haven't read marks them read a second
// later; one further down waits until you scroll to it (ChannelPosts.qml's
// markTimer). With a closure in its loop Qt before 6.12 could crash there
// (QTBUG-151325, TASK-1372): with QV4_MM_AGGRESSIVE_GC=1 and
// QV4_JIT_CALL_THRESHOLD=0 this file shows it (half a minute).
Item {
    id: top
    width: 1000
    height: 500

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    AppHostBackend { id: appHostBackend }
    FilesBackend { id: filesBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.call = callBackend
        Backends.settings = settingsBackend
        Backends.appHost = appHostBackend
        Backends.files = filesBackend
    }

    // The Conversation's part ChannelPosts asks of its host.
    QtObject {
        id: host
        property string editingId: ""
        property string chatId: "19:posts-marks@thread.tacv2"
        property var quickReactions: ["like", "heart"]
        function replyAttached(list, i) { return false }
        function dayLabel(t) { return "" }
        function deleteFailed(m) { return false }
        function editFailed(m) { return false }
        function conversationStamp(t) { return "" }
        function highlight(m) { return null }
        function menuOpenFor(id) { return false }
        function splitReactions(reactions) { return { main: reactions || [], overflow: [] } }
    }

    function msg(id, text, extra) {
        return Object.assign({ id: id, kind: "message", text: text, html: "<p>" + text + "</p>", sender: "OST Test 1",
                               sender_mri: "8:orgid:a", mine: false, time: "2026-12-20T10:00:00.000Z",
                               reactions: [], files: [] }, extra || {})
    }

    SignalSpy { id: read; signalName: "repliesRead" }

    TestCase {
        name: "ChannelPostsMarksRead"
        when: windowShown

        function test_replies_on_the_screen_are_read_a_second_later() {
            tryVerify(() => Application.state === Qt.ApplicationActive)
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/ChannelPosts.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const tall = "word ".repeat(500)
            const messages = [msg("200", tall), msg("201", "a reply", { root_id: "200" }),
                              msg("300", tall), msg("301", "a reply", { root_id: "300" }),
                              msg("400", tall), msg("401", "a reply", { root_id: "400" }), msg("402", "the newest", { root_id: "400" })]
            const cp = createTemporaryObject(c, top, { width: 1000, height: 500, host: host, messages: messages, channelReadTo: 100 })
            verify(cp)
            read.target = cp
            const seen = () => read.signalArguments.map(a => a[0] + " to " + a[1])
            // (Opened at its newest post, as a channel is.)
            tryVerify(() => read.count > 0, 5000, "a post on the screen")
            wait(1500)
            compare(seen(), ["400 to 402"], "that one alone, to its newest reply")
            const list = cp.postSlotForTest(2).ListView.view
            list.positionViewAtBeginning()
            tryVerify(() => read.count > 1, 5000, "scrolled to")
            compare(seen()[1], "200 to 201")
        }
    }
}
