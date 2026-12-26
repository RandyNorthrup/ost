// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A tab added with "+" (Conversation.qml, TASK-0961): New page's mark (its
// page is made when the tab opens) goes to the tab added in the channel it
// was asked in, whichever channel is open when the add is answered, and to
// no other; and an added tab opens by itself only while you stay in its
// channel. The answers are AppHostBackend's channelTabResult, as its
// tab_added makes them. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 760

    Ost.Theme { id: theme }
    Backend { id: backend; mockReturns: ({ regionalFormatsJson: "{}" }) }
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

    readonly property string general: "19:general@thread.tacv2"
    readonly property string plans: "19:plans@thread.tacv2"

    TestCase {
        name: "ConversationAddedTabs"
        when: windowShown

        function conversation() {
            const c = Qt.createComponent(Qt.resolvedUrl("../qml/Conversation.qml"))
            compare(c.status, Component.Ready, c.errorString())
            const conv = createTemporaryObject(c, root, { width: 900, height: 700, isChannel: true, teamId: "team-1", chatId: root.general, chatName: "General" })
            verify(conv)
            return conv
        }
        // The add's answer for `conversation`: its tab, or a failure ("").
        function answer(conversation, tab) {
            appHostBackend.channelTabResult = JSON.stringify({ op: "add", conversation: conversation, tab: tab, ok: tab !== "", error: tab ? "" : "HTTP 500" })
        }
        // `channel`'s own tabs, as AppHostBackend gives them.
        function tabs(channel, names) {
            appHostBackend.channelTabsJson = JSON.stringify({ channel: channel, kind: "channel", tabs: names.map(n => ({ id: "tab::" + n.toLowerCase(), name: n, kind: "Extension", menu: [], context_menu: [] })) })
        }
        function go(conv, channel) { conv.chatId = channel; tabs(channel, []) }

        function init() { appHostBackend.channelTabResult = ""; appHostBackend.channelTabsJson = ""; appHostBackend.mockCalls = [] }

        function test_a_new_pages_tab_is_marked() {
            const conv = conversation()
            conv.addTabChoice("newPage")
            verify(appHostBackend.mockCalls.some(c => c[0] === "addNewPageTab" && c[2] === root.general), JSON.stringify(appHostBackend.mockCalls))
            answer(root.general, "tab::page")
            compare(conv.newPageTabs, ["tab::page"])
            // The next tab added there isn't one.
            conv.addTabChoice("newList")
            answer(root.general, "tab::list")
            compare(conv.newPageTabs, ["tab::page"])
        }
        // The case of the wrong mark: left before the page's tab was added.
        function test_the_next_channels_tab_is_not_marked() {
            const conv = conversation()
            conv.addTabChoice("newPage")
            go(conv, root.plans)
            conv.addTabChoice("newList")
            answer(root.plans, "tab::list")
            compare(conv.newPageTabs, [], "the list added in the next channel isn't a new page")
            // The page's own tab still is, answered after you left.
            answer(root.general, "tab::page")
            compare(conv.newPageTabs, ["tab::page"])
        }
        function test_a_tab_added_after_a_failed_new_page_is_not_marked() {
            const conv = conversation()
            conv.addTabChoice("newPage")
            answer(root.general, "")
            conv.addTabChoice("newList")
            answer(root.general, "tab::list")
            compare(conv.newPageTabs, [])
        }

        function test_an_added_tab_opens() {
            const conv = conversation()
            conv.addTabChoice("newList")
            answer(root.general, "tab::list")
            compare(conv.tab, "")
            tabs(root.general, ["List"])
            compare(conv.tab, "List")
        }
        // Left between the add's answer and the tabs' reload: back there
        // later, the channel opens as it always does.
        function test_an_added_tab_does_not_open_once_you_left() {
            const conv = conversation()
            conv.addTabChoice("newList")
            answer(root.general, "tab::list")
            go(conv, root.plans)
            go(conv, root.general)
            tabs(root.general, ["List"])
            compare(conv.channelTabs.map(t => t.name), ["List"])
            compare(conv.tab, "")
        }
    }
}
