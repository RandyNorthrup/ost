// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtQuick.Controls.Basic
import QtTest
import "../qml" as Ost

// A page follows the keyboard's focus and stays put under the mouse
// (FocusFollow.qml, TASK-0857).
Item {
    id: top
    width: 800; height: 300

    Rectangle { id: before; y: 250; width: 20; height: 20; activeFocusOnTab: true }
    Flickable {
        id: flick
        width: 400; height: 200; contentHeight: col.height; clip: true
        Ost.FocusFollow { view: flick }
        Column {
            id: col
            Repeater { model: 4; Rectangle { required property int index; width: 400; height: 45; activeFocusOnTab: true; objectName: "row" + index } }
            TextInput { id: field; width: 400; height: 40; text: "a longer text to select in"; font.pixelSize: 14; activeFocusOnTab: true }
            Button { id: button; width: 200; height: 40; text: "Go"; focusPolicy: Qt.StrongFocus; onClicked: t.clicks++ }
            Rectangle { id: last; width: 400; height: 200; activeFocusOnTab: true }
        }
    }

    // A page whose list arrives later.
    Flickable {
        id: loading
        x: 400; width: 400; height: 200; contentHeight: loaded.height; clip: true
        Ost.FocusFollow { id: follow; view: loading }
        Column {
            id: loaded
            Repeater { id: rows; Rectangle { width: 400; height: 45 } }
            Rectangle { id: below; width: 400; height: 40; activeFocusOnTab: true }
            Rectangle { width: 400; height: 300 }
        }
    }

    TestCase {
        id: t
        name: "FocusFollow"
        when: windowShown
        property int clicks: 0
        function init() {
            failOnWarning(/TypeError|ReferenceError|Unable to assign/)
            flick.contentY = 0
            before.forceActiveFocus()
            field.deselect()
            clicks = 0
            rows.model = 0
            loading.contentY = 0
            follow.margin = 8
            laidOut()
        }
        function laidOut() { verify(waitForPolish(top.Window.window), "laid out") }

        function test_tab_brings_what_it_reaches_into_sight() {
            for (let i = 0; i < 5; i++) keyClick(Qt.Key_Tab)
            verify(field.activeFocus)
            compare(flick.contentY, 28, "the field whole, 8 px below it")
            keyClick(Qt.Key_Tab)
            verify(button.activeFocus)
            compare(flick.contentY, 68)
        }

        // (20 of its 40 px show, at 180.)
        function test_a_click_into_a_half_hidden_field_stays_there() {
            mousePress(flick, 60, 190)
            verify(field.activeFocus)
            compare(flick.contentY, 0, "the page doesn't move under the pointer")
            mouseMove(flick, 60, 191)
            mouseRelease(flick, 60, 191)
            compare(flick.contentY, 0)
            compare(field.selectedText, "", "a click selects nothing")
            keyClick(Qt.Key_Tab)
            verify(button.activeFocus)
            compare(flick.contentY, 68, "the keyboard moves it again")
        }

        function test_a_press_on_a_half_hidden_button_counts() {
            flick.contentY = 40
            for (const y of [182, 190, 198]) {
                before.forceActiveFocus()
                mousePress(flick, 60, y)
                verify(button.activeFocus)
                compare(flick.contentY, 40)
                mouseRelease(flick, 60, y)
            }
            compare(clicks, 3)
        }

        function test_other_buttons_and_a_finger() {
            flick.contentY = 40
            const f = touchEvent(flick)
            f.press(0, flick, 60, 198).commit()
            compare(flick.contentY, 40)
            f.release(0, flick, 60, 198).commit()
            compare(clicks, 1)
            before.forceActiveFocus()
            mousePress(flick, 60, 10, Qt.RightButton)
            last.forceActiveFocus()
            compare(flick.contentY, 40, "while any button is down")
            mouseRelease(flick, 60, 10, Qt.RightButton)
        }

        function test_a_list_that_arrives_above_leaves_it_in_sight() {
            below.forceActiveFocus(Qt.TabFocusReason)
            laidOut()
            rows.model = 10
            laidOut()
            compare(loading.contentY, 298, "10 rows, itself and 8 px below it")
            rows.model = 12
            laidOut()
            compare(loading.contentY, 388)
        }

        // (A menu's rows lie against its edge: no room around them, after a
        // layout either.)
        function test_with_no_room_around_it() {
            follow.margin = 0
            below.forceActiveFocus(Qt.TabFocusReason)
            laidOut()
            rows.model = 10
            laidOut()
            compare(loading.contentY, 290, "10 rows and itself")
            rows.model = 12
            laidOut()
            compare(loading.contentY, 380)
        }

        // (Qt Quick has placed nothing yet: it's still at the top.)
        function test_the_focus_comes_before_the_layout() {
            rows.model = 10
            below.forceActiveFocus(Qt.TabFocusReason)
            compare(loading.contentY, 0)
            laidOut()
            compare(loading.contentY, 298)
        }

        function test_a_page_scrolled_by_hand_stays_there() {
            rows.model = 10
            below.forceActiveFocus(Qt.TabFocusReason)
            laidOut()
            mouseWheel(loading, 100, 100, 0, 120)
            tryVerify(() => !loading.moving)
            const y = loading.contentY
            verify(y < 298, "scrolled up: " + y)
            rows.model = 20
            laidOut()
            compare(loading.contentY, y)
        }

        // (A click that opens a row above it, say: the page would move away
        // from what was clicked.)
        function test_a_pressed_page_stays_there() {
            below.forceActiveFocus(Qt.TabFocusReason)
            laidOut()
            mousePress(loading, 100, 150)
            rows.model = 10
            laidOut()
            compare(loading.contentY, 0, "under the pointer")
            mouseRelease(loading, 100, 150)
            rows.model = 12
            laidOut()
            compare(loading.contentY, 0, "after a click")
            verify(below.activeFocus)
        }
    }
}
