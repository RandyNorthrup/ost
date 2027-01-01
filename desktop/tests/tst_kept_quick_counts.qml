// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The Quick views' counts kept from the last run (TASK-0909): shown before
// anything is read, each until its own read comes, and gone with their
// account. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 420
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend; signedIn: false }
    ChatBackend { id: chatBackend }
    SettingsBackend { id: settingsBackend }
    Component.onCompleted: {
        Backends.core = backend
        Backends.chat = chatBackend
        Backends.settings = settingsBackend
    }

    Ost.ChatList {
        id: list
        width: 420
        height: 700
        // (As Main.qml has them.)
        teams: chatBackend.teamsJson ? JSON.parse(chatBackend.teamsJson) : []
        hasMentions: mentions.mentions.length > 0
        mentionsUnread: mentions.mentions.filter(m => m.unread).length
    }
    Ost.MentionsView { id: mentions; width: 420; height: 700; visible: false; teams: list.teams }

    TestCase {
        name: "KeptQuickCounts"
        when: windowShown

        readonly property var kept: ({ saved: 3, followed: 2, followed_unread: 1, mentions_unread: 4, reminders_due: 2 })

        function init() {
            backend.signedIn = false
            chatBackend.teamsJson = ""
            chatBackend.remindersJson = ""
            chatBackend.accountGone()
            chatBackend.channelActionResult = ""
        }
        function calls(op) {
            return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === op)
        }
        function answer(op, data) {
            // (The same answer twice is told twice.)
            chatBackend.channelActionResult = ""
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: "", ok: true, data: data })
        }
        function refuse(op) {
            chatBackend.channelActionResult = JSON.stringify({ op: op, channel: "", ok: false, error: "HTTP 429" })
        }
        function due() { return list.reminders.filter(r => r.is_due).length }
        function shown() {
            return [list.savedCount, list.followedCount, list.followedUnread, list.mentionsUnread, due()].join()
        }
        function thread(id, unread) {
            return { thread_id: id, channel: id.endsWith("@thread.tacv2"), unread: unread }
        }
        function mention(id, thread, unread) {
            return { record_id: id, thread_id: thread, message_id: id, unread: unread,
                     channel: thread.endsWith("@thread.tacv2") }
        }

        function test_1_they_show_before_any_read_and_go_one_by_one() {
            compare(shown(), "0,0,0,0,0")
            const calls = () => chatBackend.mockCalls.length + backend.mockCalls.filter(c => c[0] === "showToast").length
            const before = calls()
            answer("quick-kept", kept)
            compare(shown(), "3,2,1,4,2")
            verify(list.hasMentions)
            compare(mentions.shown.length, 0, "the view itself lists no nameless mention")
            compare(calls(), before, "nothing is asked, marked or announced for them")
            // Each read replaces its own.
            answer("quick-saved", [{}])
            compare(shown(), "1,2,1,4,2")
            answer("quick-followed", [thread("19:a@thread.v2", false)])
            compare(shown(), "1,1,0,4,2")
            answer("quick-mentions", [mention("1", "19:a@thread.v2", true)])
            compare(shown(), "1,1,0,1,2")
            chatBackend.remindersJson = "[]"
            compare(shown(), "1,1,0,1,0")
            // The answer for a saved count that stands changes that alone.
            answer("quick-kept", { saved: 5 })
            compare(shown(), "5,1,0,1,0")
        }

        function test_2_a_start_asks_for_saved_only_unless_it_stands() {
            const saved = calls("quick-saved").length
            const followed = calls("quick-followed").length
            backend.signedIn = true
            compare(calls("quick-saved").length, saved + 1)
            compare(calls("quick-saved")[saved][4], "unless-unchanged")
            compare(calls("quick-followed").length, followed + 1)
            // A push that names a stream, and a quick view opened: read.
            chatBackend.quickViewsVersion += 1
            compare(calls("quick-saved")[saved + 1][4], "")
            list.quickOpen = "saved"
            compare(calls("quick-saved")[saved + 2][4], "")
            list.quickOpen = ""
        }

        function test_3_a_refused_read_keeps_them() {
            answer("quick-kept", kept)
            backend.signedIn = true
            refuse("quick-saved")
            refuse("quick-followed")
            refuse("quick-mentions")
            compare(shown(), "3,2,1,4,2")
        }

        // The teams come in after the followed threads and the mentions: a
        // count with the threads of channels gone since would jump up, then
        // down.
        function test_4_a_count_with_channels_waits_for_the_teams() {
            answer("quick-kept", kept)
            const at = []
            const note = () => at.push(list.followedCount + "/" + list.mentionsUnread)
            list.followedCountChanged.connect(note)
            list.mentionsUnreadChanged.connect(note)
            answer("quick-followed", [thread("19:a@thread.tacv2", true), thread("19:b@thread.v2", true), thread("19:gone@thread.tacv2", true)])
            answer("quick-mentions", [mention("1", "19:a@thread.tacv2", true), mention("2", "19:gone@thread.tacv2", true)])
            compare(shown(), "3,2,1,4,2", "the kept ones, until the teams are read")
            chatBackend.teamsJson = JSON.stringify([{ id: "t", channels: [{ id: "19:a@thread.tacv2" }] }])
            list.followedCountChanged.disconnect(note)
            list.mentionsUnreadChanged.disconnect(note)
            compare(shown(), "3,2,2,1,2")
            compare(at.join(), "2/1", "one step, no jump")
        }

        function test_4_the_teams_before_the_reads_change_nothing() {
            answer("quick-kept", kept)
            chatBackend.teamsJson = JSON.stringify([{ id: "t", channels: [{ id: "19:a@thread.tacv2" }] }])
            compare(shown(), "3,2,1,4,2")
            answer("quick-followed", [thread("19:a@thread.tacv2", true), thread("19:gone@thread.tacv2", true)])
            compare(shown(), "3,1,1,4,2")
        }

        function test_5_an_account_without_teams_waits_for_none() {
            answer("quick-kept", kept)
            answer("quick-followed", [thread("19:a@thread.tacv2", true)])
            compare(list.followedCount, 2)
            chatBackend.teamsJson = "[]"
            compare(list.followedCount, 1)
        }

        function test_6_they_go_with_their_account_data() {
            return [{ tag: "another account, or a refused sign-in" }, { tag: "a sign-out" }]
        }
        function test_6_they_go_with_their_account(data) {
            backend.signedIn = true
            answer("quick-kept", kept)
            compare(shown(), "3,2,1,4,2")
            if (data.tag === "a sign-out") backend.signedIn = false
            else chatBackend.accountGone()
            compare(shown(), "0,0,0,0,0")
        }

        // The kept feed's mentions stand in for the rows; what is counted is
        // the kept number, until one is read here or a new one comes.
        function test_7_the_kept_feeds_mentions_and_the_kept_count() {
            mentions.items = [{ id: "9", kind: "mention", thread_id: "19:a@thread.v2", unread: true },
                              { id: "8", kind: "mention", thread_id: "19:a@thread.v2", unread: true }]
            answer("quick-kept", { mentions_unread: 1 })
            compare(list.mentionsUnread, 1)
            compare(mentions.shown.length, 2)
            mentions.pick(mentions.shown[0])
            compare(list.mentionsUnread, 2, "the feed's own again, as without a kept count")
            // A new mention in the feed, its stream not read yet.
            answer("quick-kept", { mentions_unread: 1 })
            compare(list.mentionsUnread, 1)
            chatBackend.activityKept = false
            chatBackend.activityJson = JSON.stringify([{ id: "8", kind: "mention" }])
            compare(list.mentionsUnread, 1, "the start's own feed isn't news")
            chatBackend.activityJson = JSON.stringify([{ id: "10", kind: "mention" }, { id: "8", kind: "mention" }])
            compare(list.mentionsUnread, 2, "a new mention: the feed's own")
            mentions.items = []
        }
    }
}
