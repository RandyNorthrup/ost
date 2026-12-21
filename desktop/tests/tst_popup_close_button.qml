// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// A popover's Close (the RSVP popover's, TASK-0863): a Tab stop pressed by
// Space, Enter or Return, a Button named "Close", its focus ring for the
// keyboard's focus only. Offscreen (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 200
    height: 100

    Ost.Theme { id: theme }

    Rectangle { id: before; width: 10; height: 10; activeFocusOnTab: true }
    Ost.PopupCloseButton {
        id: close
        th: theme
        x: 100; y: 30
        property int presses: 0
        onClicked: presses++
    }

    // (A place chip's remove x: 20 px, its own glyph colour and name.)
    Ost.PopupCloseButton {
        id: chipRemove
        th: theme
        x: 150; y: 30; width: 20; height: 20
        hoverFill: false
        glyph: "#424242"
        label: "Remove OST Test Room, availability Available"
        property int presses: 0
        onClicked: presses++
    }

    TestCase {
        name: "PopupCloseButton"
        when: windowShown

        function ring(b) {
            const bg = b.background
            for (let i = 0; i < bg.children.length; i++) if (bg.children[i].objectName === "focusRing") return bg.children[i]
            return null
        }

        function test_a_button_named_close() {
            compare(close.Accessible.role, Accessible.Button)
            compare(close.Accessible.name, "Close")
            compare(close.focusPolicy, Qt.TabFocus)
            compare(close.width, 32)
            compare(close.height, 32)
        }

        function test_tab_to_it_and_press_space_or_enter_data() {
            return [{ tag: "space", key: Qt.Key_Space }, { tag: "return", key: Qt.Key_Return }, { tag: "enter", key: Qt.Key_Enter }]
        }
        function test_tab_to_it_and_press_space_or_enter(data) {
            before.forceActiveFocus()
            keyClick(Qt.Key_Tab)
            verify(close.activeFocus, "Tab reaches Close")
            verify(ring(close).visible, "the focus ring shows for the keyboard")
            const was = close.presses
            keyClick(data.key)
            compare(close.presses, was + 1)
        }

        function test_a_chips_remove_by_keyboard() {
            compare(chipRemove.Accessible.role, Accessible.Button)
            compare(chipRemove.Accessible.name, "Remove OST Test Room, availability Available")
            close.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Tab)
            verify(chipRemove.activeFocus, "Tab goes on to the chip's remove")
            verify(ring(chipRemove).visible)
            const was = chipRemove.presses
            keyClick(Qt.Key_Space)
            keyClick(Qt.Key_Return)
            compare(chipRemove.presses, was + 2)
            mouseMove(chipRemove, 10, 10)
            compare(chipRemove.background.color, Qt.rgba(0, 0, 0, 0))
            before.forceActiveFocus()
        }

        function test_a_click_presses_it_without_a_ring() {
            before.forceActiveFocus()
            const was = close.presses
            mouseClick(close, 16, 16)
            compare(close.presses, was + 1)
            verify(!close.activeFocus, "a click doesn't take the focus")
            verify(!ring(close).visible, "no focus ring after a click")
            close.forceActiveFocus(Qt.MouseFocusReason)
            verify(!ring(close).visible, "no focus ring for a mouse focus")
            before.forceActiveFocus()
        }
    }
}
