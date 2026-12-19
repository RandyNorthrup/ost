// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// The pre-join's Cancel (PreJoinCancelButton.qml): Tab and Shift+Tab stop on
// it, and Fluent's focus ring shows for keyboard focus only, not after a
// click or when the pre-join moves the focus there itself (Connecting). Space
// and Enter press it; screen readers read a button named Cancel. Offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 400
    height: 200

    Ost.Theme { id: theme }

    Rectangle {
        id: before
        x: 10; y: 10; width: 60; height: 32
        activeFocusOnTab: true
        color: activeFocus ? "#DDDDDD" : "#FFFFFF"
    }
    Ost.PreJoinCancelButton {
        id: cancel
        th: theme
        x: 100; y: 80
    }
    Rectangle {
        id: after
        x: 250; y: 10; width: 60; height: 32
        activeFocusOnTab: true
        color: activeFocus ? "#DDDDDD" : "#FFFFFF"
    }
    SignalSpy { id: clicked; target: cancel; signalName: "clicked" }

    TestCase {
        name: "PreJoinCancelFocus"
        when: windowShown

        function init() {
            clicked.clear()
            before.forceActiveFocus()
            verify(!cancel.activeFocus)
        }

        function test_tab_shows_the_ring() {
            keyClick(Qt.Key_Tab)
            verify(cancel.activeFocus, "Tab stops on Cancel")
            verify(cancel.focusRing.visible, "the ring shows for keyboard focus")
            keyClick(Qt.Key_Tab)
            verify(after.activeFocus)
            verify(!cancel.focusRing.visible)
        }

        function test_backtab_shows_the_ring() {
            after.forceActiveFocus()
            keyClick(Qt.Key_Backtab)
            verify(cancel.activeFocus, "Shift+Tab stops on Cancel")
            verify(cancel.focusRing.visible)
        }

        function test_a_click_or_moved_focus_shows_no_ring() {
            mouseClick(cancel, cancel.width / 2, cancel.height / 2)
            compare(clicked.count, 1)
            verify(!cancel.focusRing.visible, "no ring after a click")
            before.forceActiveFocus()
            cancel.forceActiveFocus()
            verify(cancel.activeFocus)
            verify(!cancel.focusRing.visible, "no ring when the pre-join moves the focus here")
        }

        function test_space_and_enter_press_it() {
            keyClick(Qt.Key_Tab)
            verify(cancel.activeFocus)
            keyClick(Qt.Key_Space)
            compare(clicked.count, 1)
            keyClick(Qt.Key_Return)
            compare(clicked.count, 2)
            keyClick(Qt.Key_Enter)
            compare(clicked.count, 3)
        }

        function test_screen_readers_read_a_cancel_button() {
            compare(cancel.Accessible.role, Accessible.Button)
            compare(cancel.Accessible.name, "Cancel")
            compare(cancel.width, 96)
            compare(cancel.height, 32)
        }
    }
}
