// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// Teams' people picker by keyboard (PeopleTagPicker.qml, TASK-0857): the
// people picked are one Tab stop, Left and Right along them, Enter or Space
// removing one; the field keeps the focus while Up and Down go through the
// matches, Enter picks one, Esc and Tab close them. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    ChatBackend { id: chatBackend }
    Component.onCompleted: { Backends.core = backend; Backends.chat = chatBackend; made.active = true }
    property int escapes: 0
    Keys.onEscapePressed: escapes++

    Rectangle { id: before; objectName: "before"; y: 370; width: 20; height: 20; activeFocusOnTab: true }
    Loader { id: made; active: false; sourceComponent: Ost.PeopleTagPicker {} }
    Rectangle { id: after; objectName: "after"; x: 40; y: 370; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "PeopleTagPickerKeys"
        scene: top
        readonly property Ost.PeopleTagPicker v: made.item as Ost.PeopleTagPicker

        function init() {
            guard()
            top.escapes = 0
            chatBackend.peopleJson = JSON.stringify([{ id: "1", name: "Dee" }, { id: "2", name: "Dev" }, { id: "3", name: "Della" }])
            made.active = false
            made.active = true
            v.picked = [{ mri: "a", name: "Ann" }, { mri: "b", name: "Bob" }, { mri: "c", name: "Cat" }]
            waitForRendering(v)
            before.forceActiveFocus()
        }
        function type(s) { for (const c of s) keyClick(c) }
        function row(name) { return named(v, name, Accessible.ListItem)[0] }
        /// The match the arrows are on, shown.
        function at(name) {
            compare(row(name).Accessible.selected, true, name)
            verify(outline(row(name)).visible, name + " shows the outline")
            onStop("Enter name", "the field keeps the focus")
        }

        function test_two_stops() {
            tabs(["Remove Ann"])
            keyClick(Qt.Key_Tab)
            onStop("Enter name")
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            onStop("Enter name")
            keyClick(Qt.Key_Backtab)
            on("Remove Ann")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_people_removed() {
            tabs(["Remove Ann"])
            keyClick(Qt.Key_Right)
            on("Remove Bob")
            keyClick(Qt.Key_Space)
            compare(v.picked.map(p => p.name), ["Ann", "Cat"], "one")
            on("Remove Cat", "on to the next")
            keyClick(Qt.Key_Return)
            on("Remove Ann", "the last gone: the one before")
            keyClick(Qt.Key_Return)
            onStop("Enter name", "none left: the field")
            keyClick(Qt.Key_Backtab)
            onStop("before", "nobody, no stop")
        }

        function test_the_matches() {
            v.focusField()
            type("de")
            verify(row("Dee"))
            verify(!outline(row("Dee")).visible, "no outline until the arrows are used")
            keyClick(Qt.Key_Down)
            at("Dev")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            at("Della")
            keyClick(Qt.Key_Down)
            at("Dee")
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Return)
            compare(v.picked.map(p => p.name), ["Ann", "Bob", "Cat", "Dev"])
            onStop("Enter name")
            compare(v.query, "")
        }

        function test_the_mark_follows_its_person() {
            v.focusField()
            type("de")
            keyClick(Qt.Key_Down)
            at("Dev")
            // (More come in for what was typed, in another order.)
            chatBackend.peopleJson = JSON.stringify([{ id: "4", name: "Dan" }, { id: "3", name: "Della" }, { id: "2", name: "Dev" }])
            at("Dev")
            keyClick(Qt.Key_Return)
            compare(v.picked.map(p => p.name), ["Ann", "Bob", "Cat", "Dev"], "the one the arrows went to")
            type("de")
            keyClick(Qt.Key_Down)
            at("Della")
            chatBackend.peopleJson = JSON.stringify([{ id: "4", name: "Dan" }, { id: "1", name: "Dee" }])
            compare(row("Dan").Accessible.selected, false, "gone: nothing marked")
            verify(!outline(row("Dan")).visible, "and no outline")
            keyClick(Qt.Key_Return)
            compare(v.picked.map(p => p.name), ["Ann", "Bob", "Cat", "Dev"], "gone: Enter picks nobody")
            compare(row("Dan").Accessible.selected, true, "it marks the first")
            verify(outline(row("Dan")).visible, "with the outline")
            keyClick(Qt.Key_Return)
            compare(v.picked.map(p => p.name), ["Ann", "Bob", "Cat", "Dev", "Dan"], "a second Enter picks it")
        }

        function test_esc_closes_the_matches_first() {
            v.focusField()
            type("de")
            keyClick(Qt.Key_Escape)
            verify(!row("Dee"), "closed")
            compare(top.escapes, 0, "Esc was theirs")
            keyClick(Qt.Key_Return)
            compare(v.picked.length, 3, "closed, Enter picks nobody")
            keyClick(Qt.Key_Escape)
            compare(top.escapes, 1, "then the dialog's")
            type("e")
            verify(row("Dee"), "more typed: open again")
            keyClick(Qt.Key_Tab)
            onStop("after")
            verify(!row("Dee"), "Tab closes them")
        }

        function test_the_mouse_removes_and_picks() {
            mouseClick(named(v, "Remove Bob")[0])
            compare(v.picked.map(p => p.name), ["Ann", "Cat"])
            verify(before.activeFocus, "a click takes no focus")
            v.focusField()
            type("de")
            waitForRendering(v)
            mouseClick(row("Dev"))
            compare(v.picked.map(p => p.name), ["Ann", "Cat", "Dev"])
        }
    }
}
