// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage team ▸ Members by keyboard (MembersView.qml, TASK-0857): each grid is
// one Tab stop, Up and Down along its people, Right to Remove from team and
// Left back to the role, whose list opens on the role they have. After a
// change the roster comes in again and every row is made anew: the keyboard
// stays with the person, or with who took a removed one's place. Real key
// events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend; userMri: "8:orgid:me" }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1000; height: 700
        sourceComponent: Ost.MembersView { teamId: "team-1"; teamThread: "19:t"; owner: true }
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "MembersViewKeys"
        scene: top
        readonly property var v: made.item
        property int answers: 0
        property int added: 0

        readonly property var everyone: [
            { mri: "8:orgid:me", name: "Me", role: "Admin" }, { mri: "8:orgid:ola", name: "Ola", role: "Admin" },
            { mri: "8:orgid:ann", name: "Ann", role: "User" }, { mri: "8:orgid:bob", name: "Bob", role: "User" },
            { mri: "8:guest:gus", name: "Gus", role: "Guest" }
        ]
        function roster(members) {
            chatBackend.channelActionResult = JSON.stringify({ op: "team-roster", channel: "19:t", ok: true, data: { members: members }, n: ++answers })
            waitForRendering(v)
        }
        function role(name, is) { return "Current role for " + name + " is " + is + ". Open the change role dropdown." }
        /// The role changes and removals asked for: [mri, update].
        function changes() {
            return chatBackend.mockCalls.filter(c => c[1] === "team-membership").map(c => { const a = JSON.parse(c[4]); return [a.mri, a.update] })
        }
        /// Whose row the focus is in.
        function person() {
            for (let p = focused(); p; p = p.parent) if (p.modelData && p.modelData.mri) return p.modelData.name
            return ""
        }
        function init() {
            guard()
            theme.highContrast = false
            made.active = false
            made.active = true
            before.forceActiveFocus()
            roster(everyone)
            chatBackend.mockCalls = []
        }
        Connections { target: t.v; function onAddMember() { t.added++ } }

        // The members arrive while the keyboard is on the second heading: it
        // stays in sight under the owners' rows.
        function test_the_members_arrive_above_the_focus() {
            made.active = false
            made.active = true
            before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            tabs(["Owners (0)", "Members and guests (0)"])
            verify(waitForPolish(top.Window.window), "laid out")
            const head = focused()
            let flick = head.parent
            while (!(flick instanceof Flickable)) flick = flick.parent
            roster(Array.from({ length: 40 }, (_, i) => ({ mri: "8:orgid:o" + i, name: "Owner " + i, role: "Admin" })).concat(everyone.slice(2)))
            on("Members and guests (3)")
            const y = head.mapToItem(flick, 0, 0).y
            verify(flick.contentHeight > flick.height * 2, "a page longer than its view")
            verify(y >= 0 && y + head.height <= flick.height, "in sight: " + y + " of " + flick.height)
        }

        function test_tab_order() {
            keyClick(Qt.Key_Tab)
            on("Add member")
            keyClick(Qt.Key_Tab)
            onStop("Search members")
            tabs(["Owners (2)", role("Me", "Owner"), "Members and guests (3)", role("Ann", "Member")])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(role("Ann", "Member"))
        }

        function test_add_member_and_sections_act_once() {
            added = 0
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Return)
            compare(added, 1)
            keyClick(Qt.Key_Space)
            compare(added, 2)
            keyClick(Qt.Key_Tab)
            tabs(["Owners (2)"])
            keyClick(Qt.Key_Space)
            compare(v.ownersOpen, false)
            tabs(["Members and guests (3)"])
            keyClick(Qt.Key_Backtab)
            on("Owners (2)", "a closed section's grid is no stop")
            keyClick(Qt.Key_Return)
            compare(v.ownersOpen, true)
        }

        function onAnn() {
            for (let i = 0; i < 6; i++) keyClick(Qt.Key_Tab)
            on(role("Ann", "Member"))
        }

        function test_arrows_in_a_grid() {
            onAnn()
            keyClick(Qt.Key_Right)
            on("Remove from team")
            compare(person(), "Ann")
            keyClick(Qt.Key_Down)
            on("Remove from team", "Down keeps to the column")
            compare(person(), "Bob")
            keyClick(Qt.Key_Left)
            on(role("Bob", "Member"))
            keyClick(Qt.Key_Down)
            on("Remove from team", "a guest's role can't change")
            compare(person(), "Gus")
            keyClick(Qt.Key_Left)
            on("Remove from team")
            keyClick(Qt.Key_Down)
            compare(person(), "Gus", "the last")
            keyClick(Qt.Key_Up)
            on(role("Bob", "Member"))
            keyClick(Qt.Key_Right)
            on("Remove from team")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on(role("Bob", "Member"), "back on who the arrows left, on their role")
            keyClick(Qt.Key_Home)
            on(role("Ann", "Member"))
            compare(changes().length, 0)
        }

        // High contrast fills the row under the mouse with its light blue:
        // the outlines of what lies on it are black there.
        function test_the_outlines_on_a_row_under_the_mouse() {
            theme.highContrast = true
            onAnn()
            ringSeenOn("#000000")
            let row = focused()
            while (!(row.modelData && row.modelData.mri)) row = row.parent
            mouseMove(row, row.width / 2, row.height / 2)
            tryVerify(() => Qt.colorEqual(row.color, theme.rowHover))
            ringSeenOn(row.color)
            keyClick(Qt.Key_Right)
            on("Remove from team")
            ringSeenOn(row.color)
            compare(faintInk(focused()), [], "its icon on the row (TASK-1280)")
            mouseMove(focused(), 16, 16)
            wait(30)
            compare(faintInk(focused()), [], "the mouse on it")
        }

        function test_a_role_by_its_list() {
            onAnn()
            keyClick(Qt.Key_Return)
            on("Member", "the list, on the role they have")
            keyClick(Qt.Key_Escape)
            on(role("Ann", "Member"), "Esc: back")
            keyClick(Qt.Key_Space)
            on("Member")
            keyClick(Qt.Key_Up)
            on("Owner")
            keyClick(Qt.Key_Return)
            compare(changes(), [["8:orgid:ann", "Promoted"]])
            on(role("Ann", "Member"))
            // The roster again: Ann among the owners.
            roster(everyone.map(m => m.name === "Ann" ? { mri: m.mri, name: m.name, role: "Admin" } : m))
            on(role("Ann", "Owner"), "with her into the other grid")
        }

        function test_removed_the_next_one_has_the_focus() {
            onAnn()
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Space)
            compare(changes(), [["8:orgid:ann", "Left"]])
            const left = everyone.filter(m => m.name !== "Ann")
            roster(left)
            on(role("Bob", "Member"), "the next one's role, not their Remove")
            keyClick(Qt.Key_End)
            on("Remove from team")
            compare(person(), "Gus")
            roster(left.filter(m => m.name !== "Gus"))
            on(role("Bob", "Member"), "the last gone: the one before")
            roster(left.filter(m => m.name !== "Bob"))
            on("Members and guests (1)", "a guest has only Remove: the section's header")
            keyClick(Qt.Key_Tab)
            on("Remove from team")
            roster(left.filter(m => m.role === "Admin"))
            on("Members and guests (0)", "none left: the section's header")
            compare(changes().length, 1)
        }

        function test_a_section_closed_around_the_keyboard() {
            onAnn()
            const head = named(v, "Members and guests (3)")[0]
            mouseClick(head, 60, 20)
            compare(v.othersOpen, false)
            on("Members and guests (3)")
        }

        // The view scrolls to who has the focus, also after the rows are made anew.
        function test_scrolls_to_the_focus() {
            v.height = 300
            const many = everyone.concat(Array.from({ length: 20 }, (_, i) => ({ mri: "8:orgid:u" + i, name: "U" + i, role: "User" })))
            roster(many)
            onAnn()
            keyClick(Qt.Key_End)
            compare(person(), "U19")
            const seen = () => { const y = focused().mapToItem(v, 0, 0).y; return y >= 74 && y + focused().height <= v.height }
            verify(seen(), "End scrolls to the last")
            roster(many.filter(m => m.name !== "U18"))
            compare(person(), "U19")
            verify(seen(), "still after the roster comes in")
        }

        /// What a screen reader hears of a role: its list only where it opens.
        function test_a_role_that_cant_change_is_its_word() {
            const heard = (name, kind) => named(v, name, kind).length
            compare(heard(role("Ann", "Member"), Accessible.ComboBox), 1)
            compare(heard("Guest", Accessible.StaticText), 1, "a guest is a guest")
            compare(heard(role("Gus", "Member")) + heard(role("Gus", "Guest")), 0, "without a list to open")
            v.owner = false
            waitForRendering(v)
            compare([heard("Owner", Accessible.StaticText), heard("Member", Accessible.StaticText)], [2, 2], "not yours to change")
            compare(heard(role("Ann", "Member")), 0)
        }

        function test_not_an_owner() {
            v.owner = false
            for (let i = 0; i < 2; i++) keyClick(Qt.Key_Tab)
            tabs(["Owners (2)", "Members and guests (3)"])
            keyClick(Qt.Key_Tab)
            onStop("after")
        }
    }
}
