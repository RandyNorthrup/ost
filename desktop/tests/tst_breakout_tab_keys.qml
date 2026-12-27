// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// A meeting chat's Breakout rooms tab by keyboard (BreakoutTab.qml, TASK-0857):
// the room actions are one Tab stop, the rooms another, the arrows going from
// card to card; the assignment's choices are a radio group before Next; the
// number of rooms is stepped in its field. Rooms made, deleted or come in anew
// leave the keyboard on its room, on the one in its place, or on Create rooms.
// Real key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 1000
    height: 700

    Ost.Theme { id: theme }
    Backend { id: backend }
    CallBackend { id: callBackend }
    Component.onCompleted: { Backends.core = backend; Backends.call = callBackend; made.active = true }

    Rectangle { id: before; objectName: "before"; y: 670; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        // (Three cards a row.)
        width: 980; height: 660
        sourceComponent: Ost.BreakoutTab { thread: "19:m"; organizer: "me" }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 670; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "BreakoutTabKeys"
        scene: top
        readonly property var v: made.item

        readonly property var people: [{ id: "8:orgid:ann", name: "Ann", upn: "", objectId: "ann", tenantId: "t", role: "attendee" }]
        function rooms(names) { return names.map(n => ({ thread: "19:" + n, name: n, participants: [], options_url: "https://example.com/" + n })) }
        function show(names, busy) {
            callBackend.meetingBreakoutJson = JSON.stringify({ thread: "19:m", loaded: true, busy: !!busy, rooms: rooms(names), people: people, settings: {} })
            waitForRendering(v)
        }
        /// What was asked for: [action, arguments].
        function asked() { return callBackend.mockCalls.filter(c => c[0] === "meetingBreakoutAction" && c[3] !== "refresh").map(c => [c[3], JSON.parse(c[4])]) }
        /// On the menu of the room `name`.
        function onRoom(name, why) {
            on("More options", why)
            let p = focused()
            while (p && !(p.modelData && p.modelData.thread)) p = p.parent
            compare(p ? p.modelData.name : "", name, why)
        }
        // (A used MenuPopup destroyed while open logs "… of null": a fault of
        // its own, known.)
        readonly property var ourFaults: /^(?![\s\S]*MenuPopup\.qml\S* TypeError: Cannot read property '\w+' of null)[\s\S]*(TypeError|ReferenceError|Unable to assign|Cannot assign|is not a function|Cannot set activeFocusOnTab)/
        function init() {
            guard(ourFaults)
            made.active = false
            made.active = true
            show([])
            callBackend.mockCalls = []
            before.forceActiveFocus()
        }
        function toRooms() { tabs(["Assign participants", "Add room"]); keyClick(Qt.Key_Tab) }

        function test_no_rooms() {
            tabs(["Rooms settings", "Create rooms", "Import from CSV"])
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            on("Import from CSV")
        }

        function test_creating_rooms() {
            tabs(["Rooms settings", "Create rooms"])
            keyClick(Qt.Key_Return)
            onStop("How many rooms do you need?", "the dialog starts in its field")
            const field = focused()
            compare(field.text, "2")
            keyClick(Qt.Key_Up)
            compare(field.text, "3")
            keyClick(Qt.Key_Down); keyClick(Qt.Key_Down); keyClick(Qt.Key_Down)
            compare(field.text, "1", "never under one")
            keyClick(Qt.Key_Up)
            tabs(["Cancel", "Add rooms"])
            keyClick(Qt.Key_Tab)
            onStop("How many rooms do you need?", "round")
            keyClick(Qt.Key_Escape)
            on("Create rooms", "Esc")
            compare(asked(), [])
            keyClick(Qt.Key_Space)
            onStop("How many rooms do you need?")
            tabs(["Cancel", "Add rooms"])
            keyClick(Qt.Key_Return)
            compare(asked().length, 1)
            compare(asked()[0][0], "create")
            compare(asked()[0][1].rooms.length, 2)
            on("Create rooms")
            show([], true)
            show(["one", "two"])
            onRoom("one", "made: a room's menu, not Add room, which adds at once")
        }

        function test_the_room_actions() {
            show(["one"])
            tabs(["Assign participants", "Add room"])
            keyClick(Qt.Key_Right)
            on("Import from CSV")
            keyClick(Qt.Key_End)
            on("Rooms settings")
            keyClick(Qt.Key_Home)
            keyClick(Qt.Key_Return)
            compare(asked(), [["add", { name: "Room 2" }]])
            show(["one"], true)
            show(["one", "Room 2"])
            on("Add room", "off while busy, then on again")
            keyClick(Qt.Key_Space)
            compare(asked().length, 2)
            keyClick(Qt.Key_Tab)
            onRoom("one")
            keyClick(Qt.Key_Backtab)
            on("Add room")
        }

        function test_from_room_to_room() {
            show(["one", "two", "three", "four", "five"])
            toRooms()
            onRoom("one")
            keyClick(Qt.Key_Right)
            onRoom("two")
            keyClick(Qt.Key_Down)
            onRoom("five", "the card under it")
            keyClick(Qt.Key_Down)
            onRoom("five", "no row further")
            keyClick(Qt.Key_Left)
            onRoom("four")
            keyClick(Qt.Key_Up)
            onRoom("one")
            keyClick(Qt.Key_End)
            onRoom("five")
            keyClick(Qt.Key_Tab)
            onStop("after", "the rooms are one stop")
            keyClick(Qt.Key_Backtab)
            onRoom("five")
            keyClick(Qt.Key_Home)
            onRoom("one")
            keyClick(Qt.Key_Tab)
            onStop("after", "from the first too")
            show(["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"])
            keyClick(Qt.Key_Backtab)
            keyClick(Qt.Key_End)
            onRoom("j")
            const low = focused().mapToItem(v, 0, 0).y
            verify(low >= 62 && low + focused().height <= v.height, "the last row scrolled into sight")
        }

        function test_a_rooms_menu() {
            show(["one", "two"])
            toRooms()
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Rename")
            keyClick(Qt.Key_Escape)
            onRoom("two", "Esc")
            keyClick(Qt.Key_Space)
            on("Rename")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(backend.mockCalls.filter(c => c[0] === "openExternal").map(c => c[1]), ["https://example.com/two"])
            onRoom("two", "picked")
        }

        function test_rooms_come_and_go_under_the_keyboard() {
            show(["one", "two", "three"])
            toRooms()
            keyClick(Qt.Key_Right)
            onRoom("two")
            show(["new", "one", "two", "three"])
            onRoom("two", "the same room")
            show(["new", "one", "three"])
            onRoom("three", "gone: the one in its place")
            show(["new"])
            onRoom("new", "the last one left")
            show([])
            on("Create rooms", "none left")
            keyClick(Qt.Key_Backtab)
            on("Rooms settings")
            show(["one"])
            on("Rooms settings", "a button still there keeps it")
            show([])
            tabs(["Create rooms"])
            show(["one"])
            onRoom("one", "somebody else made them: no hidden button keeps it")
            after.forceActiveFocus()
            show([])
            show(["one"])
            verify(after.activeFocus, "no focus taken from elsewhere")
        }

        // (Everybody in the meeting's rooms can bring a new list.)
        function test_rooms_come_in_under_a_menu_or_a_dialog() {
            show(["one", "two"])
            toRooms()
            keyClick(Qt.Key_Right)
            keyClick(Qt.Key_Return)
            on("Rename")
            show(["new", "one", "two"])
            onRoom("two", "its menu is gone with its card")
            keyClick(Qt.Key_Return)
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Return)
            tryVerify(() => v.inPopup(), 1000, "Delete two? is asked")
            show(["new", "one"])
            verify(v.inPopup(), "the question keeps the keyboard")
            keyClick(Qt.Key_Escape)
            onRoom("one", "closed: the room in its place")
        }

        function test_busy() {
            show(["one"], true)
            keyClick(Qt.Key_Tab)
            onRoom("one", "the tools are off: no stop")
        }

        function test_removing_all_from_the_tool() {
            show(["one"])
            tabs(["Assign participants", "Add room"])
            keyClick(Qt.Key_Right); keyClick(Qt.Key_Right)
            on("Remove rooms")
            show([])
            on("Create rooms", "its tool is off now")
        }

        function test_assigning() {
            show(["one", "two"])
            tabs(["Assign participants"])
            keyClick(Qt.Key_Return)
            const all = "Automatically assign 0 - 1 people to each room", manual = "Manually assign people to rooms", self = "Let people choose their rooms"
            on(all, "the choice made")
            keyClick(Qt.Key_Down)
            on(manual)
            verify(focused().Accessible.checked, "the arrows choose")
            keyClick(Qt.Key_Down)
            on(self)
            keyClick(Qt.Key_Down)
            on(all, "round")
            keyClick(Qt.Key_Up)
            on(self)
            tabs(["Cancel", "Next"])
            keyClick(Qt.Key_Tab)
            on(self, "one stop, on the one chosen")
            compare(asked(), [], "nothing before Next")
            keyClick(Qt.Key_Return)
            compare(asked(), [])
            tabs(["Cancel", "Next"])
            keyClick(Qt.Key_Space)
            compare(asked(), [["settings", { allow_select: true }]])
            on("Assign participants", "closed")
            keyClick(Qt.Key_Space)
            on(all, "from the start again")
            keyClick(Qt.Key_Escape)
            on("Assign participants")
        }

        function test_the_mouse_takes_no_focus() {
            show(["one"])
            mouseClick(named(v, "Add room")[0])
            compare(asked().length, 1)
            mouseClick(named(v, "More options")[0])
            onStop("Rename", "the menu")
            keyClick(Qt.Key_Escape)
            verify(before.activeFocus)
            mouseClick(named(v, "Assign participants")[0])
            tryVerify(() => v.inPopup())
            verify(focused().Accessible.role !== Accessible.RadioButton, "no choice outlined")
            tabs(["Automatically assign 1 people to each room"])
        }
    }
}
