// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import com.ost.desktop
import "../qml" as Ost

// Your teams and channels by keyboard (YourTeams.qml, TASK-0857): the tabs,
// the filter pills, the teams and the invites are one Tab stop each, the rest
// one apiece; Up and Down go from team to team, Left and Right between a team
// and its More, which shows as on hover. Rows made anew keep the keyboard on
// their team; an invite answered leaves it on the tabs. Real key events,
// offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1300
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1200; height: 700
        sourceComponent: Ost.YourTeams {}
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "YourTeamsKeys"
        scene: top
        readonly property var v: made.item
        property var asked: []
        Connections {
            target: t.v
            function onManageTeam(id) { t.asked = t.asked.concat([["manage", id]]) }
            function onCreateTeam() { t.asked = t.asked.concat([["create"]]) }
            function onJoinTeam() { t.asked = t.asked.concat([["join"]]) }
        }
        function team(id, name, more) { return Object.assign({ id: id, thread_id: "th-" + id, name: name, role: "member", channels: [{ id: "c-" + id, name: "General", general: true }] }, more || {}) }
        readonly property var three: [team("a", "Alpha", { role: "admin", owner: true }), team("b", "Beta"), team("c", "Gamma", { role: "admin", owner: true })]
        function load(list) { chatBackend.teamsJson = JSON.stringify(list) }
        function init() {
            guard()
            made.active = false
            chatBackend.channelActionResult = ""
            load(three)
            made.active = true
            waitForRendering(v)
            before.forceActiveFocus()
            chatBackend.mockCalls = []
            asked = []
        }
        function inRow(id, name, why) {
            tryVerify(() => { for (let p = focused(); p; p = p.parent) if (p.cells) return p.modelData.id === id && focusName() === name; return false }, 1000, (why || "") + " " + id + ": " + name)
            on(name)
        }
        readonly property string sorting: "Sort: A-Z is selected"
        function go(n) { return "Team " + n + ", Go to Manage channels" }
        function more(n) { return "Team " + n + ", More Options" }
        readonly property var head: ["Teams", "Create team", "More create team options"]
        function toRows() {
            tabs(head.concat(["All, Selected", sorting]))
            keyClick(Qt.Key_Tab)
            onStop("Search teams")
            keyClick(Qt.Key_Tab)
            inRow("a", go("Alpha"))
        }

        function test_order_and_one_stop_for_the_teams() {
            toRows()
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("a", go("Alpha"))
            keyClick(Qt.Key_Backtab)
            onStop("Search teams")
        }

        function test_tabs() {
            tabs(["Teams"])
            keyClick(Qt.Key_Right)
            on("Pending invites")
            compare(v.tab, "teams", "the arrows open nothing")
            keyClick(Qt.Key_Space)
            compare(v.tab, "pending")
            keyClick(Qt.Key_Right)
            on("Analytics")
            tabs(["Create team"])
            keyClick(Qt.Key_Backtab)
            on("Pending invites", "the open tab")
        }

        function test_create_team() {
            tabs(["Teams", "Create team"])
            keyClick(Qt.Key_Return)
            compare(asked, [["create"]])
            tabs(["More create team options"])
            keyClick(Qt.Key_Space)
            onStop("Create team", "the menu, on its first row")
            compare(focused().Accessible.role, Accessible.MenuItem)
            keyClick(Qt.Key_Escape)
            on("More create team options")
            keyClick(Qt.Key_Return)
            onStop("Create team")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(asked, [["create"], ["join"]])
        }

        function test_pills_and_sort() {
            tabs(head.concat(["All, Selected"]))
            keyClick(Qt.Key_Right)
            on("Teams you own")
            compare(v.filter, "", "the arrows pick nothing")
            keyClick(Qt.Key_Return)
            compare(v.filter, "OWNED")
            on("Teams you own, Selected")
            keyClick(Qt.Key_Right)
            on("3 more")
            keyClick(Qt.Key_Space)
            onStop("Teams with channels hidden")
            keyClick(Qt.Key_Escape)
            on("3 more")
            tabs([sorting])
            keyClick(Qt.Key_Backtab)
            on("Teams you own, Selected", "back on the chosen one")
            tabs([sorting])
            keyClick(Qt.Key_Return)
            onStop("A-Z")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.sort, "za")
            on("Sort: Z-A is selected")
        }

        function test_a_teams_row() {
            toRows()
            keyClick(Qt.Key_Return)
            compare(asked, [["manage", "a"]])
            keyClick(Qt.Key_Right)
            inRow("a", more("Alpha"))
            keyClick(Qt.Key_Down)
            inRow("b", more("Beta"), "the same button of the next")
            compare(named(v, more("Alpha")).length, 0, "only the keyboard's row shows it")
            keyClick(Qt.Key_Space)
            onStop("Hide all channels")
            keyClick(Qt.Key_Escape)
            inRow("b", more("Beta"), "back from its menu")
            keyClick(Qt.Key_Left)
            inRow("b", go("Beta"))
            keyClick(Qt.Key_End)
            inRow("c", go("Gamma"))
            keyClick(Qt.Key_Down)
            inRow("c", go("Gamma"), "stops at the end")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Space)
            compare(asked, [["manage", "a"], ["manage", "a"]])
            keyClick(Qt.Key_Tab)
            onStop("after")
            compare(named(v, more("Alpha")).length, 0, "the keyboard gone, it hides again")
        }

        function test_the_teams_come_in_again() {
            toRows()
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("b", more("Beta"))
            load([team("aa", "Aa")].concat(three))
            inRow("b", more("Beta"), "one more before it")
            load(three.filter(x => x.id !== "b"))
            inRow("c", go("Gamma"), "gone: what took its place, not its More")
            load([])
            on("All, Selected", "none left")
        }

        function test_a_long_list_scrolls() {
            load(Array.from({ length: 40 }, (_, i) => team("t" + i, "Team " + (100 + i))))
            waitForRendering(v)
            tabs(head.concat(["All, Selected", sorting]))
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_End)
            inRow("t39", go("Team 139"))
            const y = focused().mapToItem(v, 0, 0).y
            verify(y > 0 && y < v.height, "in sight")
        }

        function invites(list) {
            chatBackend.channelActionResult = JSON.stringify({ op: "invitations", ok: true, data: list.map(i => ({ id: i, channel: "Channel " + i, inviter: "Ann", organization: "Contoso", state: "Sent", expires: "" })) })
        }
        function answers() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "invitation-answer").map(c => JSON.parse(c[4])) }
        function toInvites() {
            v.tab = "pending"
            invites(["x", "y", "z"])
            waitForRendering(v)
            tabs(["Pending invites", "Create team", "More create team options"])
            keyClick(Qt.Key_Tab)
            inRow("x", "Decline")
        }

        function test_invites() {
            toInvites()
            compare(focused().Accessible.description, "Channel x")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_Down)
            inRow("y", "Decline")
            invites(["w", "x", "y", "z"])
            inRow("y", "Decline", "one more came in")
            keyClick(Qt.Key_Return)
            compare(answers(), [{ id: "y" }])
            invites(["w", "x", "z"])
            on("Pending invites", "answered: up, not on the next one's Decline")
            keyClick(Qt.Key_Return)
            compare(answers().length, 1)
        }

        function test_many_invites_scroll() {
            v.tab = "pending"
            invites(Array.from({ length: 40 }, (_, i) => "i" + i))
            waitForRendering(v)
            const inSight = () => { const y = focused().mapToItem(v, 0, 0).y; return y > 61 && y + focused().height <= v.height }
            tabs(["Pending invites", "Create team", "More create team options"])
            keyClick(Qt.Key_Tab)
            inRow("i0", "Decline")
            keyClick(Qt.Key_End)
            inRow("i39", "Decline")
            verify(inSight(), "the last one shows")
            keyClick(Qt.Key_Home)
            inRow("i0", "Decline")
            verify(inSight(), "the first one again")
        }

        function test_accept() {
            toInvites()
            keyClick(Qt.Key_Right)
            inRow("x", "Accept")
            keyClick(Qt.Key_Return)
            on("Select a team")
            compare(focused().Accessible.description, "")
            tabs(["Cancel", "Select a team"])
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "Alpha")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "Gamma", "only your own, stopping at the last")
            compare(answers().length, 0, "nothing sent yet")
            tabs(["Cancel", "Accept"])
            keyClick(Qt.Key_Space)
            compare(answers(), [{ id: "x", thread: "th-c" }])
            keyClick(Qt.Key_Escape)
            inRow("x", "Accept", "back where it was opened")
        }

        readonly property string refusal: "The channel can't be shared with this team. Pick another team or contact your admin for more info."
        readonly property string wentWrong: "Something went wrong on our end. Please try again."
        property int seq: 0
        /// The service's answer to an invite: {id, thread} as asked.
        function answered(ok, id, thread) {
            chatBackend.channelActionResult = JSON.stringify(Object.assign({ op: "invitation-answer", ok: ok, id: id, thread: thread || "", seq: ++seq }, ok ? { data: null } : { error: "Invitation: HTTP 403" }))
        }
        function lists() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction" && c[1] === "invitations").length }
        function shown(text) { return textShown(top.Overlay.overlay, text) || textShown(v, text) }
        function textShown(item, text) {
            if (!item || !item.visible) return false
            if (item.text === text && item.height > 0) return true
            for (let i = 0; i < item.children.length; ++i) if (textShown(item.children[i], text)) return true
            return false
        }

        // TASK-1277: a refused Accept keeps the dialog and the team picked,
        // with Teams' words under it, until another team is picked.
        function test_a_refused_accept_says_why_in_its_dialog() {
            toInvites()
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Select a team")
            keyClick(Qt.Key_Down)
            tabs(["Cancel", "Accept"])
            keyClick(Qt.Key_Return)
            on("Validating...")
            compare(v.lastAnnounce, "Validating...")
            keyClick(Qt.Key_Return)
            compare(answers(), [{ id: "x", thread: "th-a" }], "asked once")
            answered(false, "y", "")
            on("Validating...", "another invite's answer")
            const before = lists()
            answered(false, "x", "th-a")
            on("Select a team", "Accept went off under the keyboard")
            compare(v.lastAnnounce, refusal)
            compare(focused().Accessible.description, "Alpha. " + refusal)
            verify(shown(refusal))
            compare(lists(), before, "nothing changed: the list isn't read again")
            tabs(["Cancel", "Select a team"])
            keyClick(Qt.Key_Down)
            compare(focused().Accessible.description, "Gamma")
            verify(!shown(refusal), "another team")
            keyClick(Qt.Key_Up)
            verify(shown(refusal), "the refused one again")
            keyClick(Qt.Key_Down)
            tabs(["Cancel", "Accept"])
            keyClick(Qt.Key_Return)
            compare(answers()[1], { id: "x", thread: "th-c" })
            answered(true, "x", "th-c")
            inRow("x", "Accept", "closed")
            compare(lists(), before + 1)
            verify(!shown(refusal) && !shown(wentWrong))
        }

        function test_a_failed_answer_shows_above_the_list_until_one_works() {
            toInvites()
            keyClick(Qt.Key_Return)
            answered(false, "x", "")
            verify(shown(wentWrong))
            compare(v.lastAnnounce, wentWrong)
            inRow("x", "Decline", "the invite stays")
            const row = named(v, "Decline")[0]
            const line = v.mapFromItem(row, 0, 0).y
            v.lastAnnounce = ""
            answered(false, "x", "")
            compare(v.lastAnnounce, wentWrong, "said again")
            answered(true, "y", "")
            verify(!shown(wentWrong), "one worked")
            tryVerify(() => v.mapFromItem(row, 0, 0).y < line, 1000, "the list moved down for it")
            // Accept given up before its answer: said above the list too.
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Select a team")
            keyClick(Qt.Key_Down)
            tabs(["Cancel", "Accept"])
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Escape)
            inRow("x", "Accept")
            answered(false, "x", "th-a")
            verify(shown(refusal))
            v.tab = "teams"
            v.tab = "pending"
            verify(!shown(refusal), "gone with the tab")
        }

        function test_invites_that_cant_be_read_say_so() {
            v.tab = "pending"
            invites([])
            verify(shown("When people invite your team to a shared channel, the invite will show up here."))
            chatBackend.channelActionResult = JSON.stringify({ op: "invitations", ok: false, error: "HTTP 500" })
            verify(shown("We ran into a problem getting your pending invites."))
            verify(!shown("When people invite your team to a shared channel, the invite will show up here."))
            invites(["x"])
            verify(!shown("We ran into a problem getting your pending invites."))
        }

        function test_a_tab_opened_around_the_keyboard() {
            toRows()
            v.tab = "analytics"
            on("Analytics", "its list went")
        }

        function test_the_mouse_moves_no_focus() {
            const row = named(v, "Beta", Accessible.Row)[0]
            mouseClick(row, 400, 30)
            compare(asked, [["manage", "b"]])
            mouseMove(row, 410, 30)
            tryVerify(() => named(v, more("Beta")).length === 1)
            mouseClick(named(v, more("Beta"))[0])
            onStop("Hide all channels")
            compare(asked.length, 1, "the button in it isn't the row's")
            keyClick(Qt.Key_Escape)
            compare(focusName(), "before")
        }
    }
}
