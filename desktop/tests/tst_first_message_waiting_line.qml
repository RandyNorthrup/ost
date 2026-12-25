// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// New chat's later messages wait in Main's queue for their chat's box
// (firstMessages, TASK-1083 #1). While any waits for the chat that's open,
// a line over its compose box says "A message is waiting to be sent"; a
// message waiting for another chat doesn't show it here; once none waits
// it's gone. A screen reader hears it once as it comes, not again as the
// count changes. The typing indicator sits over it, not on it.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: JSON.stringify({ shortTime: "h:mm AP", longTime: "h:mm:ss AP", shortDate: "M/d/yyyy", shortDateNoYear: "M/d", longDate: "dddd, MMMM d, yyyy", longDateNoYear: "dddd, MMMM d" }) }) }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }
    // (What it still reads from Main.qml's context.)
    QtObject { id: chatStore; property var list: []; property var byId: ({}) }
    QtObject { id: window; property bool slackShortcuts: false }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend
        Backends.settings = settingsBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
    }

    readonly property string chat: "19:waiting@thread.v2"
    readonly property string other: "19:other@thread.v2"
    function m(text) { return { text: text, html: "", media: [], importance: "", files: [], cloud: [], clip: null } }

    TestCase {
        name: "FirstMessageWaitingLine"
        when: windowShown

        function conversation() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, top, { width: 1000, height: 760, chatId: top.chat, chatName: "Waiting", isGroup: true, messages: [] })
            verify(conv)
            waitForRendering(conv)
            return conv
        }

        function test_the_line_shows_while_a_message_waits_for_the_open_chat() {
            const conv = conversation()
            const line = conv.waitingLineForTest()
            compare(line.visible, false, "nothing waits")
            // Waiting for another chat: not this one's line.
            conv.firstQueues = ({ [top.other]: [top.m("for other")] })
            compare(line.visible, false, "another chat's message")
            conv.firstQueues = ({ [top.chat]: [top.m("two")], [top.other]: [top.m("for other")] })
            compare(line.visible, true)
            compare(line.text, "A message is waiting to be sent")
            compare(line.Accessible.name, "A message is waiting to be sent")
            // Over the box, with the typing indicator over it, not on it.
            verify(line.y + line.height <= conv.composeForTest().y, "over the box")
            conv.typingText = "OST Test 2 is typing"
            const typing = conv.typingRowForTest()
            verify(typing.visible)
            verify(typing.y + typing.height <= line.y, "the typing indicator over the line")
            // Another chat opened: its own (none here).
            conv.chatId = top.other + "-none"
            compare(line.visible, false, "a chat nothing waits for")
            conv.chatId = top.chat
            compare(line.visible, true)
            // Sent: gone.
            conv.firstQueues = ({ [top.other]: [top.m("for other")] })
            compare(line.visible, false, "none waits")
        }

        function test_a_screen_reader_hears_it_once_as_it_comes() {
            const conv = conversation()
            compare(conv.waitingAnnounced, 0)
            conv.firstQueues = ({ [top.chat]: [top.m("two"), top.m("three")] })
            compare(conv.waitingAnnounced, 1, "as it comes")
            conv.firstQueues = ({ [top.chat]: [top.m("three")] })
            conv.firstQueues = ({ [top.chat]: [top.m("three"), top.m("four")] })
            compare(conv.waitingAnnounced, 1, "not again as the count changes")
            conv.firstQueues = ({})
            conv.firstQueues = ({ [top.chat]: [top.m("five")] })
            compare(conv.waitingAnnounced, 2, "again when it comes again")
        }
    }
}
