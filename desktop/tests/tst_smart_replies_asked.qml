// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Suggested replies are asked for only where they can show (TASK-1099): not
// with Settings' Suggested replies off, in a channel or in a pane; turned
// on while a chat is open, then. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }
    Ost.Conversation { id: conversation; anchors.fill: parent; loadSource: chatBackend }

    TestCase {
        name: "SmartRepliesAsked"
        when: windowShown

        function setting(on) {
            settingsBackend.settingsJson = JSON.stringify({ props: { suggestedRepliesSettings: { suggestionsEnabled: on } } })
        }
        // (Once the switch is through, as they are asked for.)
        function asked() {
            let through = false
            Qt.callLater(() => through = true)
            tryVerify(() => through)
            return chatBackend.mockCalls.filter(c => c[0] === "loadSmartReplies").map(c => c[1])
        }
        function init() {
            conversation.chatId = ""
            conversation.isChannel = false
            conversation.pane = false
            setting(true)
            asked()
            chatBackend.mockCalls = []
        }

        function test_an_opened_chat_asks_once() {
            conversation.chatId = "19:a@thread.v2"
            compare(asked(), ["19:a@thread.v2"])
            conversation.chatId = "19:b@thread.v2"
            compare(asked(), ["19:a@thread.v2", "19:b@thread.v2"])
        }

        function test_turned_off_it_asks_nothing_until_turned_on() {
            setting(false)
            conversation.chatId = "19:a@thread.v2"
            compare(asked(), [])
            setting(true)
            compare(asked(), ["19:a@thread.v2"])
        }

        function test_a_channel_and_a_pane_ask_nothing() {
            conversation.isChannel = true
            conversation.chatId = "19:c@thread.tacv2"
            conversation.chatId = ""
            conversation.isChannel = false
            conversation.pane = true
            conversation.chatId = "19:a@thread.v2"
            compare(asked(), [])
        }
    }
}
