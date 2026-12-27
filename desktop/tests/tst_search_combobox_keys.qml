// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import "../qml" as Ost

// Fluent's Combobox with a search icon by keyboard (SearchCombobox.qml,
// TASK-0857): its field is the Tab stop and keeps the focus; Down, Enter or
// typing opens the list, what is typed filters it, Up and Down go through it,
// Enter picks once, Esc and Tab close it. Real key events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: top
    width: 600
    height: 600

    Ost.Theme { id: theme }
    property int escapes: 0
    Keys.onEscapePressed: escapes++

    Rectangle { id: before; objectName: "before"; y: 570; width: 20; height: 20; activeFocusOnTab: true }
    Ost.SearchCombobox {
        id: v
        accessibleName: "Language"
        options: ["Danish", "Dutch", "English", "French", "German", "Greek", "Italian", "Polish", "Spanish", "Swedish"].map(n => ({ key: n, label: n, sublabel: "" }))
        onPicked: k => { t.asked.push(k); current = k }
    }
    Rectangle { id: after; objectName: "after"; x: 40; y: 570; width: 20; height: 20; activeFocusOnTab: true }

    KeyTestCase {
        id: t
        name: "SearchComboboxKeys"
        scene: top
        property var asked: []

        function init() {
            failOnWarning(faults)
            v.closeList()
            v.current = "English"
            v.enabled = true
            top.escapes = 0
            asked = []
            before.forceActiveFocus()
        }
        function row(name) { return named(v.Window.contentItem, name + ", ", Accessible.ListItem)[0] }
        function at(name) {
            tryVerify(() => row(name) && row(name).Accessible.selected, 1000, name)
            verify(outline(row(name)).visible, name + " shows the outline")
            onStop("Language", "the field keeps the focus")
        }
        function shut() { tryVerify(() => !row("Danish") && !row("English") && !row("German")) }

        function test_the_list() {
            keyClick(Qt.Key_Tab)
            onStop("Language")
            keyClick(Qt.Key_Down)
            at("English")
            keyClick(Qt.Key_Down)
            at("French")
            compare(asked, [], "the arrows pick nothing")
            keyClick(Qt.Key_Return)
            compare(asked, ["French"], "once")
            shut()
            onStop("Language")
            keyClick(Qt.Key_Enter)
            at("French")
            for (let i = 0; i < 12; i++) keyClick(Qt.Key_Down)
            at("Swedish")
            keyClick(Qt.Key_Escape)
            shut()
            compare(top.escapes, 0)
            keyClick(Qt.Key_Escape)
            compare(top.escapes, 1, "closed: the page's")
            compare(asked, ["French"])
        }

        function test_typing_filters_from_the_first_letter() {
            keyClick(Qt.Key_Tab)
            keyClick("g")
            tryVerify(() => row("German"))
            verify(!row("Italian"), "the first letter filters")
            keyClick("r")
            verify(!row("Danish"))
            keyClick(Qt.Key_Down)
            at("Greek")
            keyClick(Qt.Key_Return)
            compare(asked, ["Greek"])
            shut()
        }

        function test_tab_closes_it_and_goes_on() {
            keyClick(Qt.Key_Tab)
            keyClick(Qt.Key_Up)
            at("English")
            keyClick(Qt.Key_Tab)
            onStop("after")
            shut()
            compare(asked, [])
        }

        function test_off_it_is_no_stop() {
            v.enabled = false
            keyClick(Qt.Key_Tab)
            onStop("after")
        }

        function test_the_mouse() {
            mouseClick(v, 285, 16)
            tryVerify(() => row("English"))
            verify(!outline(row("English")).visible)
            mouseClick(row("Dutch"))
            compare(asked, ["Dutch"])
            shut()
        }
    }
}
