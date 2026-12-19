// SPDX-FileCopyrightText: Copyright the OST contributors
// SPDX-License-Identifier: MIT

import QtQuick
import QtTest
import "../qml" as Ost

// CameraPermissionCoachmark.qml, pre-join's coachmark for a camera the
// desktop's privacy settings block (TASK-0825): its close button and "Open
// privacy settings" work by keyboard as Fluent's buttons do. Tab reaches
// them, Enter and Space press them, they are buttons with names to a
// screen reader, and the 2 px focus outline shows for keyboard focus only,
// not after a click. Real key and mouse events, offscreen
// (tools/ci/qml-tests.sh).
Item {
    id: root
    width: 600
    height: 400

    // What the coachmark reads from Main.qml's context.
    Ost.Theme { id: theme }

    Ost.CameraPermissionCoachmark {
        id: coachmark
        th: theme
        x: 40; y: 40
        detail: "OST needs permission to access your device. Go to System Settings ▸ Application Permissions to allow it."
        canOpenSettings: true
    }
    SignalSpy { id: opened; target: coachmark; signalName: "openSettings" }

    TestCase {
        name: "CameraPermissionCoachmark"
        when: windowShown

        function find(item, name) {
            if (item.objectName === name)
                return item
            for (let i = 0; i < item.children.length; i++) {
                const found = find(item.children[i], name)
                if (found)
                    return found
            }
            return null
        }
        function button(name) {
            const b = find(coachmark.contentItem, name)
            verify(b !== null, name)
            return b
        }
        function show() {
            coachmark.open()
            tryVerify(() => coachmark.opened, 2000, "the coachmark opened")
        }
        // Tab until `b` has the focus from Tab (it's reached by Tab at
        // all; focus it had before, from opening, doesn't count).
        function tabTo(b) {
            for (let i = 0; i < 4 && !(i > 0 && b.activeFocus); i++)
                keyClick(Qt.Key_Tab)
            verify(b.activeFocus, b.objectName + " reached by Tab")
        }

        function init() {
            opened.clear()
            coachmark.canOpenSettings = true
        }
        function cleanup() {
            coachmark.close()
            tryVerify(() => !coachmark.visible, 2000)
        }

        function test_buttonsAreNamedButtons() {
            show()
            const close = button("coachmarkClose")
            const open = button("coachmarkOpenSettings")
            compare(close.Accessible.role, Accessible.Button)
            compare(close.Accessible.name, "Close permission coachmark")
            compare(open.Accessible.role, Accessible.Button)
            compare(open.Accessible.name, "Open privacy settings")
        }

        function test_tabReachesBothAndSpaceOpensSettings() {
            show()
            const close = button("coachmarkClose")
            const open = button("coachmarkOpenSettings")
            tabTo(close)
            verify(close.visualFocus, "keyboard focus on the close button")
            compare(close.background.border.width, 2, "its focus outline")
            tabTo(open)
            verify(open.visualFocus)
            compare(open.background.border.width, 2, "its focus outline")
            keyClick(Qt.Key_Space)
            compare(opened.count, 1, "Space pressed Open privacy settings")
            tryVerify(() => !coachmark.visible, 2000, "and the coachmark closed")
        }

        function test_enterPressesEither() {
            show()
            tabTo(button("coachmarkOpenSettings"))
            keyClick(Qt.Key_Return)
            compare(opened.count, 1, "Enter pressed Open privacy settings")
            tryVerify(() => !coachmark.visible, 2000)
            show()
            tabTo(button("coachmarkClose"))
            keyClick(Qt.Key_Enter)
            tryVerify(() => !coachmark.visible, 2000, "Enter (keypad) pressed close")
            compare(opened.count, 1, "close opens nothing")
        }

        function test_noOutlineFromTheMouse() {
            show()
            const open = button("coachmarkOpenSettings")
            mousePress(open, open.width / 2, open.height / 2)
            verify(!open.visualFocus, "no keyboard focus from the mouse")
            compare(open.background.border.width, 0.67, "the resting border, not the outline")
            mouseRelease(open, open.width / 2, open.height / 2)
            compare(opened.count, 1, "a click presses it too")
        }

        function test_noSettingsButtonWithoutThePage() {
            coachmark.canOpenSettings = false
            show()
            const close = button("coachmarkClose")
            tabTo(close)
            keyClick(Qt.Key_Tab)
            verify(!button("coachmarkOpenSettings").activeFocus, "the hidden button isn't a Tab stop")
            verify(close.activeFocus, "Tab stays on the close button")
            keyClick(Qt.Key_Escape)
            tryVerify(() => !coachmark.visible, 2000, "Esc closes it")
        }
    }
}
