// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The start reads each Quick views stream once (TASK-0909): the followed
// threads aren't read again when the teams come in (they're counted again
// from the read), and Mentions isn't read again for an Activity feed that
// brings no new mention (the start's own feed read, the feed kept from the
// last run). Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 420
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

    Ost.ChatList { id: list; width: 420; height: 700 }
    Ost.MentionsView { id: mentions; width: 420; height: 700; visible: false }

    TestCase {
        name: "StartStreamReads"
        when: windowShown

        function reads(op) {
            return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === op).length
        }
        function answer(op, data) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, ok: true, data: data })
        }
        function feed(items, kept) {
            chatBackend.activityKept = kept
            chatBackend.activityJson = JSON.stringify(items)
        }
        function channel(id) {
            return { id: "t-" + id, channels: [{ id: id }] }
        }

        function test_1_followed_threads_are_counted_again_not_read_again() {
            const before = reads("quick-followed")
            answer("quick-followed", [
                { thread_id: "19:a@thread.tacv2", channel: true, unread: true },
                { thread_id: "19:b@thread.tacv2", channel: true, unread: false },
                { thread_id: "19:c@thread.v2", channel: false, unread: true }])
            // (No teams known yet: every thread counts.)
            compare(list.followedCount, 3)
            list.teams = [channel("19:a@thread.tacv2")]
            list.teams = [channel("19:a@thread.tacv2"), channel("19:z@thread.tacv2")]
            compare(reads("quick-followed"), before, "the teams coming in read nothing")
            // (A followed channel's thread counts only where its channel is.)
            compare(list.followedCount, 2)
            compare(list.followedUnread, 2)
        }

        function test_2_mentions_are_read_again_only_for_a_new_mention() {
            const before = reads("quick-mentions")
            const m = id => ({ id: id, kind: "mention" })
            // The kept feed, then the start's read (what came while closed
            // included): Mentions' own start read has them.
            feed([m("1"), { id: "2", kind: "reaction" }], true)
            feed([m("3"), m("1"), { id: "2", kind: "reaction" }], false)
            // A read with no new mention (a reaction).
            feed([{ id: "4", kind: "reaction" }, m("3"), m("1")], false)
            wait(1800)
            compare(reads("quick-mentions"), before, "no new mention: nothing read")
            // A new mention arrives.
            feed([m("5"), { id: "4", kind: "reaction" }, m("3"), m("1")], false)
            tryVerify(() => reads("quick-mentions") === before + 1, 3000, "read for the new mention")
            wait(1800)
            compare(reads("quick-mentions"), before + 1, "read once for it")
        }

        function test_3_another_account_keeps_nothing_read_for_the_one_before() {
            const m = id => ({ id: id, kind: "mention" })
            answer("quick-mentions", [{ record_id: "r-a", thread_id: "19:a@thread.v2", message_id: "1",
                                        sender: "Account A's sender", preview: "A's message", unread: true }])
            verify(mentions.loaded)
            compare(mentions.mentions.length, 1)
            mentions.selectedId = "r-a"
            const before = reads("quick-mentions")
            // views_of_another_go: accountGone, then the feed published empty.
            chatBackend.accountGone()
            feed([], false)
            compare(mentions.loaded, false, "the account before's read is gone")
            compare(mentions.records.length, 0)
            compare(mentions.mentions.length, 0, "nothing of it shows")
            compare(mentions.selectedId, "")
            compare(reads("quick-mentions"), before + 1, "this account's mentions are read")
            // This account's first feed isn't news.
            feed([m("b1")], false)
            wait(1800)
            compare(reads("quick-mentions"), before + 1, "read once")
            // A refused sign-in's order: the feed emptied first, then
            // accountGone; the next first feed isn't news either.
            feed([], false)
            chatBackend.accountGone()
            compare(reads("quick-mentions"), before + 2, "read at accountGone")
            feed([m("c1")], false)
            wait(1800)
            compare(reads("quick-mentions"), before + 2, "read once there too")
            // A new mention after that is.
            feed([m("c2"), m("c1")], false)
            tryVerify(() => reads("quick-mentions") === before + 3, 3000, "read for the new mention")
        }
    }
}
