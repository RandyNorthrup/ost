// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// Cosmetic checks for listed legacy @thread.skype channels (TASK-0875 #1):
// ComposeBox (Copilot rewrite context and edit attach menu), DraftsView,
// MentionsView, and QuickListView treat a listed legacy @thread.skype channel
// as a channel, while keeping an unlisted @thread.skype group chat as a chat.
Item {
    id: root
    width: 800
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: true }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    readonly property string listedLegacy: "19:legacy-chan@thread.skype"
    readonly property string unlistedSkype: "19:legacy-group@thread.skype"
    readonly property string modernChannel: "19:modern@thread.tacv2"
    readonly property var teamsData: [
        { id: "team-1", name: "Legacy Team", channels: [
            { id: listedLegacy, name: "Legacy General", general: false },
            { id: modernChannel, name: "Modern", general: false }
        ] }
    ]
    readonly property string teamsJsonText: JSON.stringify(teamsData)

    Ost.ComposeBox {
        id: compose
        width: 600
        anchors.bottom: parent.bottom
    }

    Ost.DraftsView {
        id: draftsView
        width: 420
        height: 400
        visible: false
    }

    Ost.MentionsView {
        id: mentionsView
        width: 420
        height: 400
        visible: false
    }

    Ost.QuickListView {
        id: quickList
        width: 420
        height: 400
        visible: false
    }

    TestCase {
        name: "LegacyChannelCosmetic"
        when: windowShown

        function init() {
            chatBackend.teamsJson = root.teamsJsonText
            chatBackend.currentChatId = ""
            compose.editing = false
            compose.chatId = ""
            draftsView.chip = ""
            draftsView.drafts = []
            mentionsView.teams = root.teamsData
            mentionsView.chats = [{ id: root.unlistedSkype, name: "Legacy Group", isGroup: true }]
            mentionsView.loaded = false
            mentionsView.records = []
            mentionsView.items = []
            mentionsView.chip = ""
            quickList.kind = "saved"
            quickList.chip = ""
            quickList.items = []
            quickList.chats = [{ id: root.unlistedSkype, name: "Legacy Group", isGroup: true }]
        }

        function test_compose_copilot_context_and_edit_attach() {
            compose.editing = true
            compose.chatId = root.listedLegacy
            compare(compose.copilotForTest().contextType, "Channel", "listed legacy channel Copilot context")
            verify(compose.editAttach, "edit attach loaded")
            compare(compose.editAttach.channel, true, "listed legacy channel edit attach is a channel's")

            // Reply thread key of a listed legacy channel is also a channel.
            compose.chatId = root.listedLegacy + ";messageid=1700000000001"
            compare(compose.copilotForTest().contextType, "Channel", "listed legacy reply Copilot context")
            compare(compose.editAttach.channel, true, "listed legacy reply edit attach")

            // Unlisted @thread.skype stays a chat (never guess from suffix alone).
            compose.chatId = root.unlistedSkype
            compare(compose.copilotForTest().contextType, "Chat", "unlisted @thread.skype Copilot context")
            compare(compose.editAttach.channel, false, "unlisted @thread.skype edit attach is a chat's")

            // Modern @thread.tacv2 stays a channel.
            compose.chatId = root.modernChannel
            compare(compose.copilotForTest().contextType, "Channel", "modern channel Copilot context")
            compare(compose.editAttach.channel, true, "modern channel edit attach")
        }

        function test_drafts_view_filters_listed_legacy_channel_under_channels() {
            draftsView.teamsJson = root.teamsJsonText
            draftsView.drafts = [
                { id: root.listedLegacy, name: "Legacy General", text: "post draft", time: 1 },
                { id: root.listedLegacy + ";messageid=42", name: "Legacy General", text: "reply draft", time: 2 },
                { id: root.unlistedSkype, name: "Legacy Group", text: "group draft", time: 3 },
                { id: root.modernChannel, name: "Modern", text: "modern draft", time: 4 }
            ]
            draftsView.chip = "channels"
            compare(
                draftsView.shown.map(d => d.id),
                [root.listedLegacy, root.listedLegacy + ";messageid=42", root.modernChannel],
                "Channels chip includes listed legacy channel and reply, excludes unlisted @thread.skype"
            )
            draftsView.chip = "chats"
            compare(
                draftsView.shown.map(d => d.id),
                [root.unlistedSkype],
                "Chats chip keeps unlisted @thread.skype and excludes listed legacy channel"
            )
        }

        function test_mentions_view_classifies_listed_legacy_channel() {
            mentionsView.items = [
                { id: "a1", kind: "mention", thread_id: root.listedLegacy, message_id: "1",
                  context: "Legacy Team", actor_name: "Alice", actor_mri: "8:orgid:a",
                  preview: "hi", time: "2026-12-27T01:00:00Z", unread: true },
                { id: "a2", kind: "mention", thread_id: root.unlistedSkype, message_id: "2",
                  context: "Legacy Group", actor_name: "Bob", actor_mri: "8:orgid:b",
                  preview: "hey", time: "2026-12-27T01:01:00Z", unread: true }
            ]
            mentionsView.chip = "channels"
            compare(mentionsView.shown.length, 1, "Channels chip shows listed legacy channel mention")
            compare(mentionsView.shown[0].thread_id, root.listedLegacy)
            compare(mentionsView.shown[0].channel, true)
            compare(mentionsView.placeOf(mentionsView.shown[0]), "Legacy General")

            mentionsView.chip = "chats"
            compare(mentionsView.shown.length, 1, "Chats chip keeps unlisted @thread.skype mention")
            compare(mentionsView.shown[0].thread_id, root.unlistedSkype)
            compare(mentionsView.shown[0].channel, false)
        }

        function test_quick_list_view_classifies_listed_legacy_channel() {
            quickList.kind = "saved"
            quickList.items = [
                { thread_id: root.listedLegacy, message_id: "1", reply_chain: "1",
                  channel: false, topic: "", sender: "Alice", sender_mri: "8:orgid:a",
                  preview: "post", time: "2026-12-27T01:00:00Z", unread: false },
                { thread_id: root.unlistedSkype, message_id: "2", reply_chain: "2",
                  channel: false, topic: "", sender: "Bob", sender_mri: "8:orgid:b",
                  preview: "msg", time: "2026-12-27T01:01:00Z", unread: false }
            ]
            quickList.chip = "channels"
            compare(quickList.shown.length, 1, "Saved Channels chip includes listed legacy channel")
            compare(quickList.shown[0].thread_id, root.listedLegacy)
            compare(quickList.titleOf(quickList.shown[0]), "Legacy General")

            quickList.chip = "chats"
            compare(quickList.shown.length, 1, "Saved Chats chip keeps unlisted @thread.skype")
            compare(quickList.shown[0].thread_id, root.unlistedSkype)
        }
    }
}
