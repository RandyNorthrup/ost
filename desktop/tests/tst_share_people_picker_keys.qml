// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// OneDrive's people picker by keyboard (SharePeoplePicker.qml, TASK-0857):
// the people chosen are one Tab stop, Left and Right along them, Enter or
// Space removing one; the box keeps the focus while Up and Down go through the
// suggestions, Enter picks one, Esc closes them. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: Backends.core = backend
    property int escapes: 0
    Keys.onEscapePressed: escapes++

    Rectangle { id: before; objectName: "before"; y: 370; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        sourceComponent: Ost.SharePeoplePicker {
            width: 500
            ink: "#000000"; soft: "#605E5C"; accent: "#0078D4"; hover: "#F5F5F5"; surface: "#FFFFFF"
            chipFill: "#F3F2F1"; errorColor: "#A4262C"; fontFamily: "sans-serif"
            // (As the dialog keeps them: what is typed asks, a pick or a removal
            // makes the list anew.)
            onTyped: s => { suggestions = s ? ["Dee", "Dev", "Dot", "Dan", "Della"].map(n => t.person(n)) : [] }
            onChosen: p => { people = people.concat([p]); suggestions = [] }
            onRemoved: i => { people = people.filter((_, n) => n !== i) }
        }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 370; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "SharePeoplePickerKeys"
        scene: top
        readonly property Ost.SharePeoplePicker v: made.item as Ost.SharePeoplePicker
        function person(n) { return { Key: n, DisplayText: n, EntityType: "User", EntityData: {} } }
        readonly property string box: "Add another"

        function init() {
            guard()
            top.escapes = 0
            made.active = false
            made.active = true
            v.people = ["Ann", "Bob", "Cat"].map(n => t.person(n))
            waitForRendering(v)
            before.forceActiveFocus()
        }
        function names() { return v.people.map(p => p.DisplayText) }
        function row(name) { return named(v.Window.contentItem, name, Accessible.ListItem)[0] }
        /// The suggestion the arrows are on, shown.
        function at(name) {
            tryVerify(() => row(name) && row(name).Accessible.selected, 1000, name)
            verify(outline(row(name)).visible, name + " shows the outline")
            onStop(box, "the box keeps the focus")
        }

        function test_two_stops() {
            tabs(["Remove Ann"])
            keyClick(Qt.Key_Tab)
            onStop(box)
            keyClick(Qt.Key_Tab)
            onStop("after")
            keyClick(Qt.Key_Backtab)
            onStop(box)
            keyClick(Qt.Key_Backtab)
            on("Remove Ann")
            keyClick(Qt.Key_Backtab)
            onStop("before")
        }

        function test_people_removed() {
            tabs(["Remove Ann"])
            keyClick(Qt.Key_Right)
            on("Remove Bob")
            keyClick(Qt.Key_Return)
            compare(names(), ["Ann", "Cat"], "one")
            on("Remove Cat", "on to the next")
            keyClick(Qt.Key_Space)
            on("Remove Ann", "the last gone: the one before")
            keyClick(Qt.Key_Space)
            compare(names(), [])
            onStop("To: Name, group, or email", "none left: the box")
            keyClick(Qt.Key_Backtab)
            onStop("before", "nobody, no stop")
        }

        function test_the_suggestions() {
            v.input.forceActiveFocus()
            keyClick("d")
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Down)
            at("Dee")
            keyClick(Qt.Key_Down)
            at("Dev")
            keyClick(Qt.Key_End)
            at("Dev")
            keyClick(Qt.Key_Up)
            keyClick(Qt.Key_Up)
            at("Della")
            const list = row("Della").parent.parent
            verify(list.contentY > 0, "scrolled along")
            keyClick(Qt.Key_Enter)
            compare(names(), ["Ann", "Bob", "Cat", "Della"])
            onStop(box)
            keyClick("d")
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Return)
            compare(names(), ["Ann", "Bob", "Cat", "Della", "Dee"], "none gone to: the first, as before")
        }

        function test_the_mark_follows_its_person() {
            v.input.forceActiveFocus()
            keyClick("d")
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Down)
            keyClick(Qt.Key_Down)
            at("Dev")
            // (More come in for what was typed, in another order.)
            v.suggestions = ["Dan", "Dot", "Dev", "Dee"].map(n => t.person(n))
            at("Dev")
            keyClick(Qt.Key_Return)
            compare(names(), ["Ann", "Bob", "Cat", "Dev"], "the one the arrows went to")
            keyClick("d")
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Down)
            at("Dee")
            v.suggestions = ["Dan", "Dot"].map(n => t.person(n))
            tryVerify(() => !!row("Dan"))
            verify(!row("Dan").Accessible.selected && !row("Dot").Accessible.selected, "gone: none marked")
            keyClick(Qt.Key_Return)
            compare(names(), ["Ann", "Bob", "Cat", "Dev"], "gone: Enter takes nobody")
            verify(row("Dan").Accessible.selected, "it marks the first")
            keyClick(Qt.Key_Return)
            compare(names(), ["Ann", "Bob", "Cat", "Dev", "Dan"], "a second Enter takes it")
        }

        function test_esc_closes_the_suggestions_first() {
            v.input.forceActiveFocus()
            keyClick("d")
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Escape)
            tryVerify(() => !row("Dee"))
            compare(top.escapes, 0)
            keyClick(Qt.Key_Return)
            compare(names().length, 3, "closed, Enter picks nobody")
            keyClick(Qt.Key_Escape)
            compare(top.escapes, 1, "then the sheet's")
            keyClick("e")
            tryVerify(() => !!row("Dee"), 1000, "more typed: open again")
            keyClick(Qt.Key_Tab)
            onStop("after")
            tryVerify(() => !row("Dee"))
        }

        function test_the_mouse_takes_no_focus() {
            mouseClick(named(v, "Remove Bob")[0])
            compare(names(), ["Ann", "Cat"])
            verify(before.activeFocus)
        }
    }
}
