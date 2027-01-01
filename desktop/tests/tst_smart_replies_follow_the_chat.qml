// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Suggested replies are asked for the chat just opened, by its own kind
// (TASK-0986). The main window binds the pane's chatId and isChannel to the
// open chat, and which of the two follows it first isn't fixed: a chat
// opened from a channel got no suggestions when chatId came first, and a
// channel opened from a chat was asked for them. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: stage
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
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

    readonly property string chat: "19:replies@thread.v2"
    readonly property string channel: "19:replies@thread.tacv2"

    Component { id: paneC; Ost.Conversation { width: stage.width; height: stage.height; loadSource: chatBackend } }

    TestCase {
        name: "SmartRepliesFollowTheChat"
        when: windowShown

        // What was asked for once the switch is through (after everything
        // the switch left for later).
        function asked() {
            let through = false
            Qt.callLater(() => through = true)
            tryVerify(() => through)
            const ids = chatBackend.mockCalls.filter(c => c[0] === "loadSmartReplies").map(c => c[1])
            chatBackend.mockCalls = []
            return ids
        }
        function open(pane, id, chatIdFirst) {
            const channel = id === stage.channel
            if (chatIdFirst) { pane.chatId = id; pane.isChannel = channel }
            else { pane.isChannel = channel; pane.chatId = id }
        }

        function test_by_its_own_kind_data() { return [{ tag: "chatId first", chatIdFirst: true }, { tag: "isChannel first", chatIdFirst: false }] }
        function test_by_its_own_kind(data) {
            const pane = createTemporaryObject(paneC, stage)
            open(pane, stage.channel, data.chatIdFirst)
            compare(asked(), [], "a channel has none")
            open(pane, stage.chat, data.chatIdFirst)
            compare(asked(), [stage.chat], "the chat opened from the channel")
            open(pane, stage.channel, data.chatIdFirst)
            compare(asked(), [], "the channel opened from the chat")
            open(pane, "", data.chatIdFirst)
            compare(asked(), [], "nothing open")
        }
    }
}
