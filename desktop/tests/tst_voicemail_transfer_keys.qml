// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import com.ost.desktop
import "../qml" as Ost

// The voicemail transfer picker by keyboard (VoicemailTransferPicker.qml,
// TASK-0857): the box keeps the focus while Up and Down go through the
// suggestions, Enter picks one, Esc and Tab close them; with a target, Delete
// is the stop; the two taking each other's place hand the keyboard on. Real
// key events, offscreen (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 400

    Ost.Theme { id: theme }
    Backend { id: backend }
    Component.onCompleted: { Backends.core = backend; made.active = true }
    property int escapes: 0
    Keys.onEscapePressed: escapes++

    Rectangle { id: before; objectName: "before"; y: 370; width: 20; height: 20; activeFocusOnTab: true }
    Loader {
        id: made
        active: false
        sourceComponent: Ost.VoicemailTransferPicker {
            onPicked: (mri, oid, name) => t.asked.push(name)
            onRemoved: { t.asked.push("removed"); targetMri = "" }
        }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 370; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "VoicemailTransferPickerKeys"
        scene: top
        readonly property Ost.VoicemailTransferPicker v: made.item as Ost.VoicemailTransferPicker
        readonly property string box: "Type a name or number"
        readonly property string typed: "4255550100"
        readonly property string number: "+1 425-555-0100, External"
        property var asked: []

        function init() {
            guard()
            top.escapes = 0
            asked = []
            made.active = false
            made.active = true
            waitForRendering(v)
            before.forceActiveFocus()
        }
        function type(s) { for (const c of s) keyClick(c) }
        function row(name) { return named(v.Window.contentItem, name, Accessible.ListItem)[0] }
        function at(name) {
            tryVerify(() => row(name) && row(name).Accessible.selected, 1000, name)
            verify(outline(row(name)).visible, name + " shows the outline")
            onStop(box, "the box keeps the focus")
        }

        function test_the_suggestions() {
            keyClick(Qt.Key_Tab)
            onStop(box)
            type(typed)
            tryVerify(() => !!row(number))
            verify(!outline(row(number)).visible, "no outline until the arrows are used")
            keyClick(Qt.Key_Down)
            at(number)
            keyClick(Qt.Key_Down)
            at(number)
            keyClick(Qt.Key_Up)
            at(number)
            compare(asked, [])
            keyClick(Qt.Key_Return)
            compare(asked, ["+1 425-555-0100"], "once")
            onStop(box)
            keyClick(Qt.Key_Return)
            compare(asked.length, 1, "closed, Enter picks nobody")
            type(typed)
            tryVerify(() => !!row(number))
            keyClick(Qt.Key_Enter)
            compare(asked.length, 2, "without the arrows: the first")
        }

        function test_the_mark_follows_its_row() {
            keyClick(Qt.Key_Tab)
            type("de")
            v.people = [{ id: "1", name: "Dee" }, { id: "2", name: "Dev" }]
            v.peopleQuery = "de"
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Down)
            at("Dev")
            // (More people come in for what was typed, in another order.)
            v.people = [{ id: "3", name: "Dan" }, { id: "4", name: "Dot" }, { id: "2", name: "Dev" }]
            at("Dev")
            keyClick(Qt.Key_Return)
            compare(asked, ["Dev"], "the one the arrows went to")
            type("de")
            v.people = [{ id: "1", name: "Dee" }, { id: "2", name: "Dev" }]
            tryVerify(() => !!row("Dee"))
            keyClick(Qt.Key_Down)
            at("Dev")
            v.people = [{ id: "3", name: "Dan" }, { id: "1", name: "Dee" }]
            tryVerify(() => !!row("Dan"))
            verify(!row("Dan").Accessible.selected && !row("Dee").Accessible.selected, "gone: nothing marked")
            keyClick(Qt.Key_Return)
            compare(asked, ["Dev"], "gone: Enter chooses nobody")
            at("Dan")
            keyClick(Qt.Key_Return)
            compare(asked, ["Dev", "Dan"], "a second Enter chooses it")
        }

        function test_esc_and_tab_close_them() {
            keyClick(Qt.Key_Tab)
            type(typed)
            tryVerify(() => !!row(number))
            keyClick(Qt.Key_Escape)
            tryVerify(() => !row(number))
            compare(v.query, "")
            compare(top.escapes, 0)
            keyClick(Qt.Key_Escape)
            compare(top.escapes, 1, "nothing typed: the page's")
            type(typed)
            tryVerify(() => !!row(number))
            keyClick(Qt.Key_Tab)
            onStop("after")
            tryVerify(() => !row(number))
        }

        function test_the_target_and_the_box_change_places() {
            keyClick(Qt.Key_Tab)
            onStop(box)
            v.targetName = "Dee"
            v.targetMri = "8:orgid:Dee"
            on("Delete", "picked: its button")
            keyClick(Qt.Key_Tab)
            onStop("after", "one stop")
            keyClick(Qt.Key_Backtab)
            on("Delete")
            keyClick(Qt.Key_Space)
            compare(asked, ["removed"], "once")
            onStop(box, "gone: the box")
        }

        function test_a_target_leaves_a_focus_elsewhere() {
            v.targetMri = "8:orgid:Dee"
            wait(0)
            verify(before.activeFocus)
            mouseClick(named(v, "Delete")[0])
            compare(asked, ["removed"])
            wait(0)
            verify(before.activeFocus)
        }
    }
}
