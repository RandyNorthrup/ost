// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Manage team by keyboard (ManageTeam.qml, TASK-0857): the tabs, the filter
// pills and the channels are one Tab stop each; in the channels Up and Down go
// from one to the next, Left and Right between its name, Hide and More. The
// teams coming in again make every row anew: the keyboard stays on its
// channel, or on the one that took its place. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1100
    height: 800

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend }

    Rectangle { id: before; objectName: "before"; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        y: 30; width: 1000; height: 700
        sourceComponent: Ost.ManageTeam { teamId: "team-1" }
    }
    Rectangle { id: after; objectName: "after"; y: 760; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "ManageTeamKeys"
        scene: top
        readonly property var v: made.item
        property var opened: []
        Connections { target: t.v; function onOpenChannel(id, name) { t.opened = t.opened.concat([id]) } }

        function channels(n) { return [{ id: "gen", name: "General", general: true }].concat(Array.from({ length: n }, (_, i) => ({ id: "c" + i, name: "Channel " + String.fromCharCode(97 + i) }))) }
        function teams(list) { chatBackend.teamsJson = JSON.stringify([{ id: "team-1", name: "Team", owner: true, channels: list }]) }
        function init() {
            guard()
            theme.highContrast = false
            made.active = false
            teams(channels(3))
            made.active = true
            waitForRendering(v)
            before.forceActiveFocus()
            chatBackend.mockCalls = []
            opened = []
        }
        function asked() { return chatBackend.mockCalls.filter(c => c[0] === "channelAction").map(c => [c[1], c[3]]) }
        /// The channel whose row the focus is in, by now.
        function inRow(id, name, why) {
            tryVerify(() => { for (let p = focused(); p; p = p.parent) if (p.cells) return p.modelData.id === id && focusName() === name; return false }, 1000, (why || "") + " " + id + ": " + name)
            on(name)
        }
        readonly property string sorting: "Sort: A-Z is selected"
        /// Tab into the channels.
        function toRows() {
            tabs(["Channels", "More options", "All", sorting, "Add channel"])
            keyClick(Qt.Key_Tab)
            onStop("Search channels")
            keyClick(Qt.Key_Tab)
            inRow("gen", "Go to channel")
        }

        function test_order_and_one_stop_for_the_channels() {
            toRows()
            compare(focused().Accessible.description, "General")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("gen", "Go to channel")
            keyClick(Qt.Key_Backtab)
            onStop("Search channels")
        }

        function test_tabs() {
            tabs(["Channels"])
            keyClick(Qt.Key_Right)
            on("Members")
            compare(v.tab, "channels")
            keyClick(Qt.Key_Return)
            compare(v.tab, "members")
            on("Members")
            tabs(["More options"])
            keyClick(Qt.Key_Space)
            tryVerify(() => focused().Accessible.role === Accessible.MenuItem)
            keyClick(Qt.Key_Escape)
            on("More options")
            keyClick(Qt.Key_Backtab)
            on("Members", "the open tab")
        }

        function test_pills() {
            tabs(["Channels", "More options", "All"])
            keyClick(Qt.Key_Right)
            on("Shown for you")
            compare(v.filter, "all", "the arrows pick nothing")
            keyClick(Qt.Key_Space)
            compare(v.filter, "shown")
            keyClick(Qt.Key_Right)
            on("4 more")
            keyClick(Qt.Key_Return)
            onStop("Hidden", "the menu, on its first row")
            keyClick(Qt.Key_Escape)
            on("4 more")
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Backtab)
            on("Shown for you", "back on the chosen one")
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Space)
            onStop("Hidden")
            keyClick(Qt.Key_Return)
            compare(v.filter, "hidden")
            on("Hidden", "the pill, named by what it filters")
        }

        function test_sort_and_add() {
            tabs(["Channels", "More options", "All", sorting])
            keyClick(Qt.Key_Return)
            onStop("A-Z")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.sort, "za")
            on("Sort: Z-A is selected")
            tabs(["Add channel"])
            keyClick(Qt.Key_Space)
            tryVerify(() => v.createChannelForTest().opened)
            keyClick(Qt.Key_Escape)
            tryVerify(() => !v.createChannelForTest().visible)
            on("Add channel")
        }

        // High contrast fills the row under the mouse with its light blue:
        // the outlines of what lies on it are black there; Hide has a fill of
        // its own, black.
        function test_the_outlines_on_a_row_under_the_mouse() {
            theme.highContrast = true
            toRows()
            ringSeenOn("#000000")
            keyClick(Qt.Key_Down)
            inRow("c0", "Go to channel")
            let row = focused()
            while (!row.cells) row = row.parent
            mouseMove(row, row.width / 2, row.height / 2)
            tryVerify(() => Qt.colorEqual(row.color, theme.rowHover))
            ringSeenOn(row.color)
            keyClick(Qt.Key_Right)
            inRow("c0", "Hide")
            ringSeenOn(focused().color)
            keyClick(Qt.Key_Right)
            inRow("c0", "More section options")
            ringSeenOn(row.color)
            compare(faintInk(focused()), [], "its icon on the row (TASK-1280)")
        }

        function test_arrows_in_the_channels() {
            toRows()
            keyClick(Qt.Key_Left)
            inRow("gen", "Go to channel", "the first already")
            keyClick(Qt.Key_Right)
            inRow("gen", "Hide")
            keyClick(Qt.Key_Down)
            inRow("c0", "Hide", "Down keeps to the column")
            keyClick(Qt.Key_Right)
            inRow("c0", "More section options")
            keyClick(Qt.Key_Right)
            inRow("c0", "More section options")
            keyClick(Qt.Key_End)
            inRow("c2", "More section options")
            keyClick(Qt.Key_Down)
            inRow("c2", "More section options")
            keyClick(Qt.Key_Home)
            inRow("gen", "More section options")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            inRow("c0", "More section options", "back where it left")
            keyClick(Qt.Key_Left)
            keyClick(Qt.Key_Left)
            inRow("c0", "Go to channel")
            keyClick(Qt.Key_Return)
            compare(opened, ["c0"], "opened once")
            compare(asked().length, 0)
        }

        function test_a_rows_menu() {
            toRows()
            keyClick(Qt.Key_End)
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Right)
            inRow("c2", "More section options")
            keyClick(Qt.Key_Space)
            tryVerify(() => focused().Accessible.role === Accessible.MenuItem)
            keyClick(Qt.Key_Escape)
            inRow("c2", "More section options")
        }

        function test_hidden_under_the_keyboard() {
            v.filter = "shown"
            tabs(["Channels", "More options", "Shown for you", sorting, "Add channel"])
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Right)
            inRow("c0", "Hide")
            keyClick(Qt.Key_Space)
            compare(asked(), [["hide", "c0"]])
            const list = channels(3)
            teams(list)
            inRow("c0", "Hide", "the teams came in: the same channel")
            teams([{ id: "new", name: "A new one" }].concat(list))
            inRow("c0", "Hide", "one more before it: still the same")
            teams(list)
            inRow("c0", "Hide", "and gone again")
            list[1].shown = false
            teams(list)
            inRow("c1", "Go to channel", "hidden: the one in its place, not on its Hide")
            teams([list[1]])
            on("Shown for you", "none left: the filter")
        }

        // Scrolled away by the wheel, the keyboard's row stays made, and the
        // list doesn't jump back to it; a key goes on from it.
        function test_scrolls_to_the_focus_and_not_back() {
            teams(channels(20))
            v.height = 400
            toRows()
            keyClick(Qt.Key_End)
            inRow("c19", "Go to channel")
            const y = focused().mapToItem(v, 0, 0).y
            verify(y > 150 && y + focused().height <= v.height, "in sight: " + y)
            let list = focused()
            while (list.contentY === undefined) list = list.parent
            list.contentY = 0
            waitForRendering(v)
            compare(list.contentY, 0)
            inRow("c19", "Go to channel")
            keyClick(Qt.Key_Up)
            inRow("c18", "Go to channel")
            verify(list.contentY > 0)
        }

        function test_a_tab_closed_around_the_keyboard() {
            toRows()
            v.tab = "analytics"
            on("Analytics")
        }
    }
}
