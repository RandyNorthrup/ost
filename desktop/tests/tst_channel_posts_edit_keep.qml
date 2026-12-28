// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// A post or reply being edited in a posts channel (ChannelPosts.qml) keeps
// its edit box while the channel changes (TASK-0918): a reply to the post
// being edited or to another, a new post, a reaction, the scheduled replies
// read again. The posts and each card's replies were plain arrays as their
// views' models, so each change made every card again. Offscreen, with the
// backends' stand-ins (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 1000
    height: 900

    // What ChannelPosts reads from Main.qml's context.
    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: {
        Backends.core = backend; Backends.chat = chatBackend; Backends.call = callBackend; Backends.settings = settingsBackend
        Backends.calendar = calendarBackend; Backends.files = filesBackend; Backends.appHost = appHostBackend
        made.active = true
    }
    ChatBackend { id: chatBackend }
    CallBackend { id: callBackend }
    SettingsBackend { id: settingsBackend }
    CalendarBackend { id: calendarBackend }
    FilesBackend { id: filesBackend }
    AppHostBackend { id: appHostBackend }

    // The Conversation's part ChannelPosts asks of its host.
    QtObject {
        id: host
        property string editingId: ""
        property string chatId: "19:posts-edit-keep@thread.tacv2"
        function replyAttached(list, i) { return false }
        function dayLabel(t) { return "" }
        function deleteFailed(m) { return false }
        function missedChannels(m) { return null }
        function missedChannelNames(e) { return [] }
        function editFailed(m) { return false }
        function conversationStamp(t) { return "" }
        function highlight(id) {}
        function menuOpenFor(id) { return false }
        function splitReactions(reactions) { return { shown: reactions || [], more: [] } }
    }

    function msg(id, text, extra) {
        return Object.assign({ id: id, kind: "message", text: text, html: "<p>" + text + "</p>", sender: "OST Test 2",
                               sender_mri: "8:orgid:me", mine: true, time: "2026-12-20T10:00:00.000Z",
                               reactions: [], files: [] }, extra || {})
    }
    readonly property var base: [msg("200", "a post"), msg("201", "its reply", { root_id: "200" }), msg("300", "another post")]

    // (Made once the registry has its backend, as in the app, where each
    // backend is in it from its construction on.)
    Loader {
        id: made
        active: false
        sourceComponent: Ost.ChannelPosts {
            width: 1000
            height: 900
            host: root.postsHost
            messages: root.base
        }
    }
    readonly property QtObject postsHost: host
    readonly property Ost.ChannelPosts cp: made.item as Ost.ChannelPosts

    /// The edit box (an editing ComposeBox) somewhere under `item`.
    function editBoxIn(item) {
        if (!item) return null
        if (item.editing === true && typeof item.draftState === "function") return item
        for (const c of item.children) { const b = root.editBoxIn(c); if (b) return b }
        return null
    }
    function editBox() {
        for (let i = 0; i < 4; i++) { const b = root.editBoxIn(root.cp.postSlotForTest(i)); if (b) return b }
        return null
    }

    TestCase {
        name: "ChannelPostsEditKeep"
        when: windowShown

        function init() {
            root.cp.messages = root.base
            root.cp.scheduledReplies = []
        }
        function cleanup() { host.editingId = "" }

        function test_a_post_being_edited_keeps_its_edit() {
            host.editingId = "200"
            tryVerify(() => root.editBox() !== null, 2000, "the post's edit box opens")
            const box = root.editBox()
            box.objectName = "typed in"
            // A reply to it, a new post, a reaction to the other post.
            root.cp.messages = root.base.concat([root.msg("202", "a new reply", { root_id: "200", mine: false })])
            compare(root.editBox(), box)
            root.cp.messages = root.cp.messages.concat([root.msg("400", "a new post", { mine: false })])
            compare(root.editBox(), box)
            root.cp.messages = root.cp.messages.map(m => m.id === "300" ? Object.assign({}, m, { reactions: [{ key: "like", count: 1, mine: false, users: [] }] }) : m)
            compare(root.editBox(), box)
            compare(root.editBox().objectName, "typed in")
        }

        function test_a_reply_being_edited_keeps_its_edit() {
            host.editingId = "201"
            tryVerify(() => root.editBox() !== null, 2000, "the reply's edit box opens")
            const box = root.editBox()
            box.objectName = "typed in"
            root.cp.messages = root.base.concat([root.msg("301", "a reply to the other post", { root_id: "300", mine: false })])
            compare(root.editBox(), box)
            root.cp.scheduledReplies = [{ id: "7002", conversation: host.chatId + ";messageid=300", send_at_ms: 1797800000000,
                                     message: root.msg("7002", "later", { root_id: "300" }) }]
            compare(root.editBox(), box)
            compare(root.editBox().objectName, "typed in")
        }
    }
}
