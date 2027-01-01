// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The loading spinner is the open chat's (TASK-1029): another chat opened
// while one loads waits its own 300 ms for it, whether the last one's
// spinner showed or was about to. Judged at the switch itself, never by how
// long something took.
// Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend; currentChatId: "19:one@thread.v2" }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }
    Ost.Conversation { id: pane; anchors.fill: parent; chatId: chatBackend.currentChatId; loadSource: chatBackend }
    SignalSpy { id: delayRuns; signalName: "runningChanged" }

    TestCase {
        name: "MessagesLoadingSwitch"
        when: windowShown

        function named(name) {
            for (let i = 0; i < pane.data.length; ++i)
                if (pane.data[i] && pane.data[i].objectName === name) return pane.data[i]
            return null
        }
        function init() {
            chatBackend.messagesLoading = false
            chatBackend.currentChatId = "19:one@thread.v2"
        }

        function test_a_shown_spinner_doesnt_go_over_to_the_next_chat() {
            const spin = named("messagesLoading")
            verify(spin, "the spinner")
            chatBackend.messagesLoading = true
            tryVerify(() => spin.visible, 5000, "the first chat's")
            // The next one loads too: the flag stays up through the switch.
            chatBackend.currentChatId = "19:two@thread.v2"
            verify(!spin.visible, "the last chat's spinner in the next one")
            tryVerify(() => spin.visible, 5000, "the next one's own, after its wait")
            chatBackend.messagesLoading = false
            verify(!spin.visible, "gone with its load")
        }

        function test_the_next_chat_waits_the_whole_delay() {
            const delay = named("messagesLoadingDelay")
            verify(delay, "the delay")
            chatBackend.messagesLoading = true
            verify(delay.running, "the first chat's delay")
            delayRuns.target = delay
            delayRuns.clear()
            chatBackend.currentChatId = "19:two@thread.v2"
            verify(delay.running, "the next chat's")
            verify(delayRuns.count >= 2, "stopped and started again at the switch")
            // No chat open: nothing waits.
            chatBackend.currentChatId = ""
            verify(!delay.running, "no chat, no spinner on its way")
            chatBackend.messagesLoading = false
        }
    }
}
