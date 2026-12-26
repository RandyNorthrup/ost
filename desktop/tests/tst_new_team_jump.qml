// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import com.ost.desktop
import "../qml" as Ost

// The jump to a team just made or joined (NewTeamJump.qml, TASK-0962): to
// that team only, found by its ids, while its reloads of the team list
// last; never to another team, or to the same one, on a later reload. The
// team list is ChatBackend's stand-in: as the real one, it signals nothing
// when a reload brings the list it already had. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root

    ChatBackend { id: chatBackend }
    Ost.NewTeamJump {
        id: jump
        chats: chatBackend
        every: 20
        // [name, thread, made (its Add members opens)]
        property var opened: []
        onReady: (team, made) => opened = opened.concat([[team.name, team.thread_id, made]])
    }

    TestCase {
        name: "NewTeamJump"

        readonly property var old: ({ id: "g-old", thread_id: "19:old@thread.tacv2", name: "Sales" })
        readonly property var made: ({ id: "g-new", thread_id: "19:new@thread.tacv2", name: "Sales" })
        function list(teams) { chatBackend.teamsJson = JSON.stringify(teams) }
        function reloads() { return chatBackend.mockCalls.filter(c => c[0] === "reloadTeams").length }
        // Longer than every try takes.
        function outlast() { wait(jump.every * 15) }

        function init() {
            failOnWarning(/.?/)
            jump.drop()
            list([old])
            chatBackend.mockCalls = []
            jump.opened = []
        }

        function test_the_team_opens_once_the_list_has_it_by_its_group() {
            jump.wait("g-new", "", true)
            compare(jump.opened, [])
            list([old, made])
            compare(jump.opened, [["Sales", "19:new@thread.tacv2", true]])
            // Once: not again on the next list.
            list([made])
            compare(jump.opened.length, 1)
        }
        function test_the_team_opens_once_the_list_has_it_by_its_thread() {
            jump.wait("", "19:new@thread.tacv2", false)
            list([old, made])
            compare(jump.opened, [["Sales", "19:new@thread.tacv2", false]])
        }
        // Joined with a code while already in it, or the list was quicker
        // than the answer: the reload brings nothing new, so nothing signals.
        function test_a_team_already_listed_opens_at_once() {
            list([old, made])
            jump.wait("g-new", "19:new@thread.tacv2", true)
            compare(jump.opened, [["Sales", "19:new@thread.tacv2", true]])
            outlast()
            compare(jump.opened.length, 1)
        }
        // The case of the wrong Add members: the reloads never brought the
        // team; hours later it (or anything) changes the list.
        function test_a_team_that_comes_after_the_tries_does_not_open() {
            jump.wait("g-new", "19:new@thread.tacv2", true)
            outlast()
            list([old, made])
            compare(jump.opened, [])
        }
        // A reload that brings the list as it was still counts as a try, and
        // the next one follows.
        function test_the_list_is_asked_six_times_and_no_more() {
            jump.wait("g-new", "19:new@thread.tacv2", true)
            outlast()
            compare(reloads(), 6)
        }
        // Other changes of the list (an unread mark, a channel) aren't tries.
        function test_other_changes_of_the_list_do_not_end_the_wait() {
            jump.wait("g-new", "19:new@thread.tacv2", true)
            for (let i = 0; i < 10; i++) list([Object.assign({ unread: i }, old)])
            list([old, made])
            compare(jump.opened, [["Sales", "19:new@thread.tacv2", true]])
        }
        // An answer without ids names no team: one with the same name isn't it.
        function test_a_team_with_the_same_name_does_not_open() {
            jump.wait("", "", true)
            list([Object.assign({ unread: true }, old)])
            compare(jump.opened, [])
        }
        function test_another_account_ends_the_wait() {
            jump.wait("g-new", "19:new@thread.tacv2", true)
            chatBackend.accountGone()
            list([old, made])
            compare(jump.opened, [])
        }
        // A second team made meanwhile takes over, with tries of its own.
        function test_the_last_team_asked_for_is_the_one_that_opens() {
            jump.wait("g-new", "19:new@thread.tacv2", true)
            jump.wait("g-old2", "19:old2@thread.tacv2", false)
            list([old, made])
            compare(jump.opened, [])
            list([old, made, { id: "g-old2", thread_id: "19:old2@thread.tacv2", name: "Two" }])
            compare(jump.opened, [["Two", "19:old2@thread.tacv2", false]])
        }
    }
}
